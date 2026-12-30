use super::Config;
use sqlx::{Connection, PgConnection};
use std::{env, process::Command};
use uuid::Uuid;

pub struct CopyDb(String);

impl CopyDb {
    pub fn new() -> Self {
        let db = Self(format!("ls_test_{}", Uuid::now_v7().simple()));
        db.control("copy");
        db
    }
    fn run(&self, action: &str) -> std::io::Result<std::process::Output> {
        Command::new("sh")
            .args(["../dev/local.sh", action, &self.0])
            .output()
    }
    pub fn control(&self, action: &str) {
        let out = self.run(action).expect("test database command failed");
        assert!(out.status.success(), "test database {action} failed");
        if action == "disable" {
            assert!(
                out.stdout
                    .split(|&b| b == b'\n')
                    .all(|v| v.is_empty() || v == b"t"),
                "session termination failed"
            );
        }
    }
    pub fn url(&self, key: &str) -> String {
        let base = env::var(key).expect("run make check");
        format!(
            "{}/{}?sslmode=disable",
            base.rsplit_once('/').unwrap().0,
            self.0
        )
    }
    pub fn config(&self) -> Config {
        Config::parse(|name| {
            Ok(match name {
                "APP_ENV" => Some("local".into()),
                "PRIVATE_LINK_KEY" => {
                    Some("0000000000000000000000000000000000000000000000000000000000000000".into())
                }
                "DATABASE_URL" => Some(self.url(name)),
                _ => None,
            })
        })
        .unwrap()
    }
    pub async fn app(&self) -> PgConnection {
        PgConnection::connect_with(&self.config().database)
            .await
            .expect("application connection")
    }
    pub async fn fixture(&self, sql: &'static str) {
        let mut conn = PgConnection::connect(&self.url("MIGRATION_DATABASE_URL"))
            .await
            .expect("fixture connection");
        sqlx::raw_sql(sql).execute(&mut conn).await.unwrap();
        conn.close().await.unwrap();
    }
}
impl Drop for CopyDb {
    fn drop(&mut self) {
        if std::thread::panicking() {
            // Still attempt cleanup, but preserve the original test failure.
            let _ = self.run("drop");
        } else {
            self.control("drop");
        }
    }
}
