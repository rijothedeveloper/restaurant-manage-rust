use crate::config::Config;
use sqlx::{Connection, PgPool, postgres::PgPoolOptions};
use std::time::Duration;
use uuid::Uuid;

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

pub struct RestaurantTx {
    tx: sqlx::Transaction<'static, sqlx::Postgres>,
    restaurant_id: Uuid,
    location_id: Option<Uuid>,
}

impl RestaurantTx {
    pub fn restaurant_id(&self) -> Uuid {
        self.restaurant_id
    }
    pub fn location_id(&self) -> Option<Uuid> {
        self.location_id
    }
    pub(crate) fn connection(&mut self) -> &mut sqlx::PgConnection {
        &mut self.tx
    }
    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await
    }
    pub async fn rollback(self) -> Result<(), sqlx::Error> {
        self.tx.rollback().await
    }
}

#[derive(Debug, PartialEq)]
pub struct LocationIds {
    pub location_id: Uuid,
    pub restaurant_id: Uuid,
}

#[derive(Debug, PartialEq)]
pub struct ResolvedLocation {
    pub location_id: Uuid,
    pub restaurant_id: Uuid,
    pub active: bool,
}

impl Database {
    /// Only pass trusted identifiers. The location scopes device reads in Rust,
    /// while PostgreSQL enforces the restaurant for the entire transaction.
    pub async fn begin(
        &self,
        restaurant_id: Uuid,
        location_id: Option<Uuid>,
    ) -> Result<RestaurantTx, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "SELECT pg_catalog.set_config('app.restaurant_id', $1, true)",
            restaurant_id.to_string()
        )
        .fetch_one(&mut *tx)
        .await?;
        Ok(RestaurantTx {
            tx,
            restaurant_id,
            location_id,
        })
    }

    pub async fn location_by_code(
        &self,
        code: &str,
    ) -> Result<Option<ResolvedLocation>, sqlx::Error> {
        sqlx::query_as!(
            ResolvedLocation,
            r#"SELECT location_id AS "location_id!", restaurant_id AS "restaurant_id!", active AS "active!" FROM public.location_by_code($1)"#,
            code
        )
            .fetch_optional(&self.pool).await
    }

    pub async fn active_locations(&self) -> Result<Vec<LocationIds>, sqlx::Error> {
        sqlx::query_as!(
            LocationIds,
            r#"SELECT location_id AS "location_id!", restaurant_id AS "restaurant_id!" FROM public.active_locations()"#
        )
            .fetch_all(&self.pool).await
    }
}

#[cfg(test)]
#[path = "../tests/support/copy.rs"]
mod copy;
#[cfg(test)]
mod tests;
