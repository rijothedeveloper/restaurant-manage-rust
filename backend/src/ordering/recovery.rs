//! Completion uses the subject's own quote. The sweep can only expire it.
use super::acceptance::{Caller, Error, Rules, attempt};
use crate::{
    config::{Config, Invalid},
    db::{Database, DbFailure, Overdue},
    http::{OPERATIONAL, utc_now},
    jobs::{Failure, Registry},
};
use std::{sync::Mutex, time::Duration};
use tokio::time::{Instant, timeout_at};
use uuid::Uuid;

pub(crate) const KIND: &str = "complete_confirmation";

pub(crate) fn register(kinds: &mut Registry, cfg: &Config) -> Result<(), Invalid> {
    let rules = Rules::from(cfg);
    kinds.register(KIND, move |mut job| async move {
        if job.subject_kind != "quote" {
            return Err(Failure::Code("cannot_decide"));
        }
        let mut tx = job.handle.begin().await?;
        attempt(&mut tx, job.subject_id, Caller::Job, &rules)
            .await
            .map_err(problem)?;
        tx.commit().await.map_err(DbFailure::from)?;
        Ok(())
    })
}
fn problem(e: Error) -> Failure {
    match e {
        Error::Database(e) => Failure::Database(e.into()),
        Error::Inactive => Failure::Code("location_inactive"),
        _ => Failure::Code("cannot_decide"),
    }
}

pub(crate) struct Sweep {
    db: Database,
    rules: Rules,
    limit: Duration,
    grace: Duration,
    after: Mutex<Option<Uuid>>,
}

impl Sweep {
    pub fn new(db: Database, cfg: &Config) -> Self {
        Self {
            db,
            rules: Rules::from(cfg),
            limit: cfg.sweep_limit,
            grace: cfg.confirmation_grace,
            after: Mutex::default(),
        }
    }
    async fn expire(&self, row: &Overdue, end: Instant) -> Result<(), Failure> {
        let mut tx = self
            .db
            .protected(row.restaurant_id, row.location_id, end)
            .await?;
        attempt(&mut tx, row.quote_id, Caller::Sweep, &self.rules)
            .await
            .map_err(problem)?;
        tx.commit().await.map_err(DbFailure::from)?;
        Ok(())
    }

    // Never hold the mark's mutex across a database wait. Overlapping scans
    // may visit the same row, whose locked state is authoritative.
    pub async fn run(&self) -> Result<bool, DbFailure> {
        let end = Instant::now() + self.limit;
        let after = *self.after.lock().unwrap();
        let rows = timeout_at(end, self.db.overdue(self.rules.expiry, after))
            .await
            .map_err(|_| DbFailure::pool_timeout())??;
        let count = rows.len();
        let mut success = true;
        for row in rows {
            if end.saturating_duration_since(Instant::now()).as_millis() == 0 {
                return Ok(success);
            }
            let result = timeout_at(end + self.grace, self.expire(&row, end))
                .await
                .unwrap_or(Err(Failure::Code("cannot_decide")));
            let quote_id = row.quote_id;
            if let Err(e) = result {
                success = false;
                let (kind, detail) = match &e {
                    Failure::Code(code) => ("error", *code),
                    Failure::Database(db) if db.unavailable() => {
                        tracing::warn!(target:OPERATIONAL,time=%utc_now(),level="warn",event="sweep_failed",%quote_id,kind="unavailable",detail=db.detail());
                        return Err(db.clone());
                    }
                    Failure::Database(db) => ("database", db.detail()),
                };
                tracing::error!(target:OPERATIONAL,time=%utc_now(),level="error",event="sweep_failed",%quote_id,kind,detail);
            }
            // Retry the interrupted quote on recovery. A quote-specific
            // failure still advances the cursor so later quotes get a turn.
            *self.after.lock().unwrap() = Some(quote_id);
        }
        if count < 100 {
            *self.after.lock().unwrap() = None;
        }
        Ok(success)
    }
}
