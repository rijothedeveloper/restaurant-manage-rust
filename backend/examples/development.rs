use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use std::{os::unix::fs::PermissionsExt, process::ExitCode};

const CERT: &str = "TLS_CERT_FILE";
const KEY: &str = "TLS_KEY_FILE";

fn config() -> Result<axum_server::tls_rustls::RustlsConfig, &'static str> {
    let cert =
        CertificateDer::from_pem_file(std::env::var(CERT).map_err(|_| CERT)?).map_err(|_| CERT)?;
    let path = std::env::var(KEY).map_err(|_| KEY)?;
    let metadata = std::fs::symlink_metadata(&path).map_err(|_| KEY)?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o777 != 0o600 {
        return Err(KEY);
    }
    let key = PrivateKeyDer::from_pem_file(path).map_err(|_| KEY)?;
    let mut cfg = rustls::ServerConfig::builder_with_provider(
        rustls::crypto::aws_lc_rs::default_provider().into(),
    )
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![cert], key)
    .map_err(|_| "TLS_CERT_FILE TLS_KEY_FILE")?;
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(axum_server::tls_rustls::RustlsConfig::from_config(
        cfg.into(),
    ))
}

async fn schedule(app: axum::Router, secret: String, mut stop: tokio::sync::watch::Receiver<bool>) {
    use tower::ServiceExt;
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            biased;
            _=stop.wait_for(|s|*s)=>return,
            _=interval.tick()=>{}
        }
        let request = axum::http::Request::post("/internal/tick")
            .header("x-ls-tick-secret", &secret)
            .body(axum::body::Body::empty())
            .expect("validated tick setting");
        let _ = app.clone().oneshot(request).await;
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cfg = match config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Missing or invalid setting: {e}");
            return ExitCode::FAILURE;
        }
    };
    logicshades::start_with(
        Default::default(),
        axum::Router::new(),
        logicshades::config::OriginRule::Development,
        async move |listener: tokio::net::TcpListener,
                    app: axum::Router,
                    mut stop: tokio::sync::watch::Receiver<bool>| {
            let handle = axum_server::Handle::new();
            let signal = handle.clone();
            let end = stop.clone();
            tokio::spawn(async move {
                let _ = stop.wait_for(|s| *s).await;
                signal.graceful_shutdown(None);
            });
            let scheduler = std::env::var("TICK_SECRET")
                .ok()
                .map(|secret| tokio::spawn(schedule(app.clone(), secret, end)));
            let result = axum_server::from_tcp_rustls(listener.into_std()?, cfg)?
                .http1_only()
                .handle(handle)
                .serve(app.into_make_service_with_connect_info::<std::net::SocketAddr>())
                .await;
            if let Some(task) = scheduler {
                if result.is_err() {
                    task.abort();
                }
                let _ = task.await;
            }
            result
        },
    )
    .await
}
