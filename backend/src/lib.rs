pub mod config;
pub mod db;
pub mod http;
pub mod jobs;
pub mod menu;
pub mod ordering;
pub mod pricing;
pub mod restaurants;

use crate::{
    config::{Config, OriginRule},
    db::{Database, MIGRATIONS},
};
use std::process::ExitCode;
use tracing_subscriber::util::SubscriberInitExt;

pub async fn start(kinds: jobs::Registry, limited: axum::Router<Database>) -> ExitCode {
    start_with(
        kinds,
        limited,
        OriginRule::Loopback,
        async |listener, app, mut stop| {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
            )
            .with_graceful_shutdown(async move {
                let _ = stop.wait_for(|s| *s).await;
            })
            .await
        },
    )
    .await
}

pub async fn start_with(
    mut kinds: jobs::Registry,
    limited: axum::Router<Database>,
    origins: OriginRule,
    serve: impl AsyncFnOnce(
        tokio::net::TcpListener,
        axum::Router,
        tokio::sync::watch::Receiver<bool>,
    ) -> std::io::Result<()>,
) -> ExitCode {
    let cfg = match Config::load_for(origins) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    http::log_subscriber(std::io::stdout, cfg.log_level).init();
    // Panic payloads may contain request data. Failed handlers return a sanitized 500.
    http::install_panic_hook();
    let db = Database::new(&cfg, MIGRATIONS);
    if let Err(e) = ordering::recovery::register(&mut kinds, &cfg) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    let runner = match jobs::Runner::new(db.clone(), cfg.jobs, kinds) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let Ok(listener) = http::listen(&cfg).await else {
        eprintln!("Cannot listen on PORT");
        return ExitCode::FAILURE;
    };
    let app = http::router(db, runner.clone(), axum::Router::new(), limited, &cfg);
    let background = runner.start();
    let serving = serve(listener, app, runner.signal());
    tokio::pin!(serving);
    let result = tokio::select! {
        _=tokio::signal::ctrl_c()=>{runner.stop();serving.await},
        result=&mut serving=>{runner.stop();result}
    };
    let _ = background.await;
    tracing::event!(target: http::OPERATIONAL, tracing::Level::INFO, time = %http::utc_now(), level = "info", event = "stopped", port = cfg.port);
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
