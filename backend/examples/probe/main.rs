mod routes;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    logicshades::start(routes::routes()).await
}
