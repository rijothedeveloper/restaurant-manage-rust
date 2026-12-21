use crate::config::Config;
use sqlx::{Connection, PgPool, postgres::PgPoolOptions};
use std::time::Duration;

pub const MIGRATIONS: &[&str] = include!(concat!(env!("OUT_DIR"), "/versions.rs"));

#[derive(Clone)]
pub struct Database {
    pool: PgPool,
    known: &'static [&'static str],
    limit: Duration,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum Failure {
    #[error("database_unreachable")]
    Unreachable,
    #[error("migration_missing")]
    Missing,
}

impl Database {
    pub fn new(config: &Config, known: &'static [&'static str]) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(config.pool_max)
            .acquire_timeout(config.acquire_timeout)
            .connect_lazy_with(config.database.clone());
        Self {
            pool,
            known,
            limit: config.health_timeout,
        }
    }
    pub async fn health(&self) -> Result<(), Failure> {
        tokio::time::timeout(self.limit, self.check())
            .await
            .unwrap_or(Err(Failure::Unreachable))
    }
    async fn check(&self) -> Result<(), Failure> {
        let mut conn = self
            .pool
            .acquire()
            .await
            .map_err(|_| Failure::Unreachable)?;
        conn.ping().await.map_err(|_| Failure::Unreachable)?;
        if self.known.is_empty() {
            return Ok(());
        }
        let applied: Vec<String> =
            sqlx::query_scalar("SELECT version FROM public.schema_migrations")
                .fetch_all(&mut *conn)
                .await
                .map_err(|e| {
                    if e.as_database_error().is_some() {
                        Failure::Missing
                    } else {
                        Failure::Unreachable
                    }
                })?;
        if current(self.known, &applied) {
            Ok(())
        } else {
            Err(Failure::Missing)
        }
    }
}
fn current(known: &[&str], applied: &[String]) -> bool {
    known.iter().all(|v| applied.iter().any(|a| a == v))
}
#[test]
fn migration_comparison() {
    let applied = ["1".into(), "3".into()];
    assert!(current(&[], &[]));
    assert!(!current(&["1", "2"], &applied));
    assert!(current(&["1"], &applied));
}
