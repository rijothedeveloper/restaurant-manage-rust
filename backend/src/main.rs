#[tokio::main]
async fn main() -> std::process::ExitCode {
    logicshades::start(axum::Router::new()).await
}
