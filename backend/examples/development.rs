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
        axum::Router::new(),
        logicshades::config::OriginRule::Development,
        async move |listener: tokio::net::TcpListener, app: axum::Router| {
            let handle = axum_server::Handle::new();
            let signal = handle.clone();
            tokio::spawn(async move {
                tokio::signal::ctrl_c().await.unwrap();
                signal.graceful_shutdown(None);
            });
            axum_server::from_tcp_rustls(listener.into_std()?, cfg)?
                .http1_only()
                .handle(handle)
                .serve(app.into_make_service_with_connect_info::<std::net::SocketAddr>())
                .await
        },
    )
    .await
}
