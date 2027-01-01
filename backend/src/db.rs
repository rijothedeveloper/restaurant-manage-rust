use crate::config::Config;
use sqlx::{Connection, PgPool, postgres::PgPoolOptions};
use std::time::Duration;
use uuid::Uuid;

pub const MIGRATIONS: &[&str] = include!(concat!(env!("OUT_DIR"), "/versions.rs"));

#[derive(Clone)]
pub struct Database {
    pool: PgPool,
    known: &'static [&'static str],
    job_attempts: i32,
    limit: Duration,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum Failure {
    #[error("database_unreachable")]
    Unreachable,
    #[error("migration_missing")]
    Missing,
    #[error("runner_stalled")]
    RunnerStalled,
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
            job_attempts: config.jobs.max_attempts,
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

pub(crate) enum Commit {
    NotStarted,
    Unknown,
    Complete(Result<(), sqlx::Error>),
}

enum Transaction {
    Ordinary(sqlx::PgTransaction<'static>),
    Protected(Protected),
}

// Retain ownership of the physical connection even during COMMIT. Dropping
// an unfinished protected operation must never put that session back in use.
struct Protected {
    conn: sqlx::pool::PoolConnection<sqlx::Postgres>,
    finished: bool,
}
impl Drop for Protected {
    fn drop(&mut self) {
        if !self.finished {
            self.conn.close_on_drop();
        }
    }
}
impl Protected {
    async fn execute(&mut self, commit: bool) -> Result<(), sqlx::Error> {
        if commit {
            sqlx::query!("COMMIT").execute(&mut *self.conn).await?;
        } else {
            sqlx::query!("ROLLBACK").execute(&mut *self.conn).await?;
        }
        Ok(())
    }
    async fn finish(mut self, commit: bool) -> Result<(), sqlx::Error> {
        self.execute(commit).await?;
        self.finished = true;
        Ok(())
    }
    // Keep ownership through the clock check, even for a successful COMMIT.
    fn classify_commit(
        mut self,
        result: Result<(), sqlx::Error>,
        deadline: tokio::time::Instant,
    ) -> Commit {
        if tokio::time::Instant::now() >= deadline {
            return Commit::Unknown;
        }
        self.finished = result.is_ok();
        Commit::Complete(result)
    }
}

pub(crate) struct Overdue {
    pub quote_id: Uuid,
    pub restaurant_id: Uuid,
    pub location_id: Uuid,
}

pub struct RestaurantTx {
    job_attempts: i32,
    tx: Transaction,
    restaurant_id: Uuid,
    location_id: Option<Uuid>,
}

impl RestaurantTx {
    pub(crate) fn job_attempts(&self) -> i32 {
        self.job_attempts
    }
    pub fn restaurant_id(&self) -> Uuid {
        self.restaurant_id
    }
    pub fn location_id(&self) -> Option<Uuid> {
        self.location_id
    }
    pub(crate) fn connection(&mut self) -> &mut sqlx::PgConnection {
        match &mut self.tx {
            Transaction::Ordinary(tx) => tx,
            Transaction::Protected(t) => &mut t.conn,
        }
    }
    pub async fn commit(self) -> Result<(), sqlx::Error> {
        match self.tx {
            Transaction::Ordinary(tx) => tx.commit().await,
            Transaction::Protected(t) => t.finish(true).await,
        }
    }
    pub(crate) async fn commit_before(self, deadline: tokio::time::Instant) -> Commit {
        let Transaction::Protected(mut guard) = self.tx else {
            unreachable!("only protected transactions have a response deadline")
        };
        if tokio::time::Instant::now() >= deadline {
            return Commit::NotStarted;
        }
        let Ok(result) = tokio::time::timeout_at(deadline, guard.execute(true)).await else {
            return Commit::Unknown;
        };
        guard.classify_commit(result, deadline)
    }
    pub async fn rollback(self) -> Result<(), sqlx::Error> {
        match self.tx {
            Transaction::Ordinary(tx) => tx.rollback().await,
            Transaction::Protected(t) => t.finish(false).await,
        }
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

#[derive(Debug, Clone, PartialEq)]
pub struct DbFailure {
    unavailable: bool,
    detail: String,
}

impl DbFailure {
    pub(crate) fn pool_timeout() -> Self {
        Step::Acquire.classify(sqlx::Error::PoolTimedOut)
    }

    pub(crate) fn unavailable(&self) -> bool {
        self.unavailable
    }

    pub(crate) fn detail(&self) -> &str {
        match self.detail.as_str() {
            "timeout_setting" if self.unavailable => "timeout_setting",
            detail @ ("pool_timeout" | "io") => detail,
            code if sqlstate(code) => code,
            _ => "none",
        }
    }
}

fn sqlstate(code: &str) -> bool {
    code.len() == 5
        && code
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

#[test]
fn database_diagnostics_only_expose_classified_details() {
    for (detail, expected) in [
        ("pool_timeout", "pool_timeout"),
        ("io", "io"),
        ("42P01", "42P01"),
        ("invalid marker", "none"),
        ("abcde", "none"),
        ("ABCDE1", "none"),
    ] {
        let failure = DbFailure {
            unavailable: false,
            detail: detail.into(),
        };
        assert_eq!(failure.detail(), expected);
    }
}

#[derive(Clone, Copy)]
enum Step {
    Acquire,
    Statement,
}

impl Step {
    fn classify(self, error: sqlx::Error) -> DbFailure {
        match error {
            sqlx::Error::Io(_) => DbFailure {
                unavailable: true,
                detail: "io".into(),
            },
            sqlx::Error::PoolTimedOut if matches!(self, Self::Acquire) => DbFailure {
                unavailable: true,
                detail: "pool_timeout".into(),
            },
            sqlx::Error::Database(e) => self.code(e.code().as_deref()),
            _ => self.code(None),
        }
    }

    fn code(self, code: Option<&str>) -> DbFailure {
        let code = code.filter(|v| sqlstate(v));
        DbFailure {
            unavailable: code.is_some_and(|v| {
                matches!(self, Self::Acquire)
                    || v.starts_with("08")
                    || matches!(v, "57P01" | "57P02" | "57P03")
            }),
            detail: code.unwrap_or("none").into(),
        }
    }
}

impl From<sqlx::Error> for DbFailure {
    fn from(error: sqlx::Error) -> Self {
        Step::Statement.classify(error)
    }
}

impl Database {
    async fn acquire(&self) -> Result<sqlx::pool::PoolConnection<sqlx::Postgres>, DbFailure> {
        self.pool
            .acquire()
            .await
            .map_err(|e| Step::Acquire.classify(e))
    }

    /// Only pass trusted identifiers. The location scopes device reads in Rust,
    /// while PostgreSQL enforces the restaurant for the entire transaction.
    pub async fn begin(
        &self,
        restaurant_id: Uuid,
        location_id: Option<Uuid>,
    ) -> Result<RestaurantTx, DbFailure> {
        // Separate acquisition failures from BEGIN while keeping SQLx's owned
        // transaction and automatic rollback. This hidden constructor may change
        // on upgrade. Recheck abandoned_begin and clean_after_{commit,rollback,
        // statement_error,drop,cancellation} before accepting a driver upgrade.
        let mut tx = sqlx::Transaction::begin(self.acquire().await?, None).await?;
        sqlx::query!(
            "SELECT pg_catalog.set_config('app.restaurant_id', $1, true)",
            restaurant_id.to_string()
        )
        .fetch_one(&mut *tx)
        .await?;
        Ok(RestaurantTx {
            job_attempts: self.job_attempts,
            tx: Transaction::Ordinary(tx),
            restaurant_id,
            location_id,
        })
    }

    pub(crate) async fn protected(
        &self,
        restaurant_id: Uuid,
        location: Uuid,
        deadline: tokio::time::Instant,
    ) -> Result<RestaurantTx, DbFailure> {
        self.begin_limited(restaurant_id, location, deadline, None)
            .await
    }

    pub(crate) async fn job_transaction(
        &self,
        restaurant_id: Uuid,
        location: Uuid,
        limit: Duration,
    ) -> Result<RestaurantTx, DbFailure> {
        // The runner times the entire run. Its transaction gets the full
        // run limit so that cancellation normally wins before PostgreSQL.
        self.begin_limited(
            restaurant_id,
            location,
            tokio::time::Instant::now() + limit,
            Some(limit),
        )
        .await
    }

    async fn begin_limited(
        &self,
        restaurant_id: Uuid,
        location: Uuid,
        deadline: tokio::time::Instant,
        job_limit: Option<Duration>,
    ) -> Result<RestaurantTx, DbFailure> {
        let no_time = DbFailure::pool_timeout;
        let conn = tokio::time::timeout_at(deadline, self.acquire())
            .await
            .map_err(|_| no_time())??;
        if deadline
            .saturating_duration_since(tokio::time::Instant::now())
            .as_millis()
            == 0
        {
            return Err(no_time());
        }
        let mut guard = Protected {
            conn,
            finished: false,
        };
        let c = &mut *guard.conn;
        sqlx::query!("BEGIN").execute(&mut *c).await?;
        let initial =
            sqlx::query_scalar!(r#"SELECT current_setting('transaction_timeout') AS "initial!""#)
                .fetch_one(&mut *c)
                .await?;
        if initial != "0" {
            let _ = sqlx::query!("ROLLBACK").execute(&mut *c).await;
            return Err(DbFailure {
                unavailable: true,
                detail: "timeout_setting".into(),
            });
        }
        let ms = job_limit
            .unwrap_or_else(|| deadline.saturating_duration_since(tokio::time::Instant::now()))
            .as_millis();
        if ms == 0 {
            return Err(no_time());
        }
        sqlx::query!(
            "SELECT pg_catalog.set_config('transaction_timeout',$1,true)",
            ms.to_string()
        )
        .fetch_one(&mut *c)
        .await?;
        sqlx::query!(
            "SELECT pg_catalog.set_config('app.restaurant_id', $1, true)",
            restaurant_id.to_string()
        )
        .fetch_one(c)
        .await?;
        Ok(RestaurantTx {
            tx: Transaction::Protected(guard),
            restaurant_id,
            location_id: Some(location),
            job_attempts: self.job_attempts,
        })
    }

    pub(crate) async fn overdue(
        &self,
        age: Duration,
        after: Option<Uuid>,
    ) -> Result<Vec<Overdue>, DbFailure> {
        let ms = age.as_millis() as i64;
        let mut conn = self.acquire().await?;
        Ok(sqlx::query_as!(Overdue,r#"SELECT quote_id AS "quote_id!",restaurant_id AS "restaurant_id!",location_id AS "location_id!" FROM public.overdue_confirmations($1::bigint * interval '1 millisecond',$2)"#,ms,after).fetch_all(&mut *conn).await?)
    }

    pub async fn location_by_code(
        &self,
        code: &str,
    ) -> Result<Option<ResolvedLocation>, DbFailure> {
        let mut conn = self.acquire().await?;
        sqlx::query_as!(
            ResolvedLocation,
            r#"SELECT location_id AS "location_id!", restaurant_id AS "restaurant_id!", active AS "active!" FROM public.location_by_code($1)"#,
            code
        )
            .fetch_optional(&mut *conn).await.map_err(Into::into)
    }

    pub(crate) async fn due_jobs(
        &self,
        kinds: &[String],
    ) -> Result<Vec<crate::jobs::Due>, DbFailure> {
        let mut conn = self.acquire().await?;
        sqlx::query_as!(crate::jobs::Due,r#"SELECT job_id AS "job_id!",restaurant_id AS "restaurant_id!",kind AS "kind!" FROM public.due_jobs($1)"#,kinds)
            .fetch_all(&mut *conn).await.map_err(Into::into)
    }

    pub async fn active_locations(&self) -> Result<Vec<LocationIds>, DbFailure> {
        let mut conn = self.acquire().await?;
        sqlx::query_as!(
            LocationIds,
            r#"SELECT location_id AS "location_id!", restaurant_id AS "restaurant_id!" FROM public.active_locations()"#
        )
            .fetch_all(&mut *conn).await.map_err(Into::into)
    }
}

#[cfg(test)]
#[path = "../tests/support/copy.rs"]
pub(crate) mod copy;
#[cfg(test)]
mod tests;
