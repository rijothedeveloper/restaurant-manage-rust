use logicshades::{
    config::Config,
    db::{Database, MIGRATIONS},
    http,
};
use std::process::ExitCode;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> ExitCode {
    let cfg = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    http::log_subscriber(std::io::stdout, cfg.log_level).init();
    // Panic payloads may contain request data. Failed handlers return a sanitized 500.
    std::panic::set_hook(Box::new(|_| {}));
    let Ok(listener) = http::listen(&cfg).await else {
        eprintln!("Cannot listen on PORT");
        return ExitCode::FAILURE;
    };
    let app = http::router(Database::new(&cfg, MIGRATIONS), axum::Router::new());
    let result = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await;
    tracing::event!(target: "logicshades", tracing::Level::INFO, time = %http::utc_now(), level = "info", event = "stopped", port = cfg.port);
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
