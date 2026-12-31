mod routes;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let mut kinds = logicshades::jobs::Registry::default();
    kinds
        .register("panic_job", |_| async { panic!("private-job-marker") })
        .unwrap();
    kinds.register("next_job", |_| async { Ok(()) }).unwrap();
    logicshades::start(kinds, routes::routes()).await
}
