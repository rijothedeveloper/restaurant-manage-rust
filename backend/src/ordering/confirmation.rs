//! One budget from arrival. Work before COMMIT can wait briefly for the
//! server's timeout report. An in-flight COMMIT has no such grace.
use super::{
    Settings,
    acceptance::{self, Caller, Error, Outcome, Record, Rules},
};
use crate::db::{Commit, Database, DbFailure, ResolvedLocation};
use std::time::Duration;
use tokio::time::{Instant, timeout_at};

pub(crate) struct Confirmation<'a> {
    pub location: ResolvedLocation,
    pub code: &'a str,
    pub digest: Option<[u8; 32]>,
    pub input: Option<(i32, i32)>,
    pub sessions: &'a Settings,
    pub rules: &'a Rules,
    pub deadline: Instant,
    pub grace: Duration,
}

pub(crate) enum Failure {
    Invalid,
    Unauthorized,
    Deadline,
    Database(DbFailure),
    Decision(Error),
}
impl From<DbFailure> for Failure {
    fn from(e: DbFailure) -> Self {
        Self::Database(e)
    }
}
impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Self::Decision(e)
    }
}
impl From<sqlx::Error> for Failure {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e.into())
    }
}

async fn work<T>(
    deadline: Instant,
    grace: Duration,
    work: impl Future<Output = Result<T, Failure>>,
) -> Result<T, Failure> {
    let result = timeout_at(deadline + grace, work)
        .await
        .map_err(|_| Failure::Deadline)?;
    let cut = match &result {
        Err(Failure::Database(e)) => {
            e.detail() == "25P04" || (e.detail() == "pool_timeout" && remaining_ms(deadline) == 0)
        }
        Err(Failure::Decision(Error::Database(e))) => e
            .as_database_error()
            .is_some_and(|e| e.code().as_deref() == Some("25P04")),
        _ => false,
    };
    if cut || (result.is_err() && Instant::now() >= deadline) {
        return Err(Failure::Deadline);
    }
    result
}
fn remaining_ms(deadline: Instant) -> u128 {
    deadline
        .saturating_duration_since(Instant::now())
        .as_millis()
}

fn deadline_response(record: &Record, charged: bool) -> Result<Outcome, Failure> {
    if matches!(record, Record::Attempt(_)) && !charged {
        Ok(Outcome::Processing)
    } else {
        Err(Failure::Deadline)
    }
}

impl Confirmation<'_> {
    pub async fn confirm<T>(
        &self,
        db: &Database,
        take: impl FnOnce() -> Result<T, Error>,
        failed: impl FnOnce(T, Option<&sqlx::Error>),
    ) -> Result<Outcome, Failure> {
        let r = self.location.restaurant_id;
        let l = self.location.location_id;
        let (tx, record, charge, version) = work(self.deadline, self.grace, async {
            let mut tx = db.protected(r, l, self.deadline).await?;
            if !crate::restaurants::restaurant(&mut tx)
                .await?
                .is_some_and(|r| r.status == "active")
                || !crate::restaurants::locations(&mut tx)
                    .await?
                    .iter()
                    .any(|loc| loc.status == "active" && loc.public_code == self.code)
            {
                tx.rollback().await?;
                return Err(Error::Inactive.into());
            }
            // Preserve the public location check ahead of validation errors.
            let Some((revision, version)) = self.input else {
                tx.rollback().await?;
                return Err(Failure::Invalid);
            };
            let Some(session) = self
                .sessions
                .session(&mut tx, self.code, self.digest, false)
                .await?
            else {
                tx.rollback().await?;
                return Err(Failure::Unauthorized);
            };
            match acceptance::record(&mut tx, session.id, revision, version, self.rules).await {
                Ok((record, charge)) => Ok((tx, record, charge, version)),
                Err(Error::Database(e)) => Err(e.into()),
                Err(Error::Storage(e)) => Err(e.into()),
                Err(e) => {
                    tx.rollback().await?;
                    Err(e.into())
                }
            }
        })
        .await?;
        // A D4 match already proves durability, even if the response
        // deadline elapsed while receiving the database result.
        if Instant::now() >= self.deadline {
            return deadline_response(&record, charge);
        }
        let ticket = if charge {
            match take() {
                Ok(ticket) => Some(ticket),
                Err(e) => {
                    work(self.deadline, self.grace, async {
                        tx.rollback().await?;
                        Ok(())
                    })
                    .await?;
                    return if Instant::now() >= self.deadline {
                        Err(Failure::Deadline)
                    } else {
                        Err(e.into())
                    };
                }
            }
        } else {
            None
        };
        match tx.commit_before(self.deadline).await {
            Commit::NotStarted => {
                if let Some(t) = ticket {
                    failed(t, None)
                }
                return deadline_response(&record, charge);
            }
            Commit::Unknown => return deadline_response(&record, charge),
            Commit::Complete(Err(e)) if cut_commit(&e) => {
                return deadline_response(&record, charge);
            }
            Commit::Complete(Err(e)) => {
                if let Some(t) = ticket {
                    failed(t, Some(&e))
                }
                return Err(e.into());
            }
            Commit::Complete(Ok(())) => {}
        }
        let id = match record {
            Record::Answer(answer) => return Ok(answer),
            Record::Attempt(id) => id,
        };
        if remaining_ms(self.deadline) == 0 {
            return Ok(Outcome::Processing);
        }
        let attempt = work(self.deadline, self.grace, async {
            let mut tx = db.protected(r, l, self.deadline).await?;
            let answer = acceptance::attempt(&mut tx, id, Caller::Request(version), self.rules)
                .await?
                .ok_or(Error::Internal)?;
            Ok((tx, answer))
        })
        .await;
        let (tx, answer) = match attempt {
            Err(Failure::Deadline) => return Ok(Outcome::Processing),
            other => other?,
        };
        match tx.commit_before(self.deadline).await {
            Commit::NotStarted | Commit::Unknown => Ok(Outcome::Processing),
            Commit::Complete(Err(e)) if cut_commit(&e) => Ok(Outcome::Processing),
            Commit::Complete(Err(e)) => Err(e.into()),
            Commit::Complete(Ok(())) => Ok(answer),
        }
    }
}
fn cut_commit(e: &sqlx::Error) -> bool {
    e.as_database_error()
        .is_some_and(|d| d.code().as_deref() == Some("25P04"))
}

#[tokio::test]
async fn late_record_result_preserves_only_a_durable_repeat() {
    let deadline = Instant::now();
    let id = uuid::Uuid::nil();
    for (record, charge, pending) in [
        (Record::Attempt(id), false, true),
        (Record::Attempt(id), true, false),
        (
            Record::Answer(Outcome::Incomplete(vec!["cart"])),
            false,
            false,
        ),
    ] {
        let result = work(deadline, Duration::from_millis(250), async { Ok(record) })
            .await
            .and_then(|record| deadline_response(&record, charge));
        assert!(matches!(
            (pending, result),
            (true, Ok(Outcome::Processing)) | (false, Err(Failure::Deadline))
        ));
    }
}
