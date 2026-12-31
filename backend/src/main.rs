#[tokio::main]
async fn main() -> std::process::ExitCode {
    logicshades::start(Default::default(), axum::Router::new()).await
}
