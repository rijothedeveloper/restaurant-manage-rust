use super::*;

#[derive(Debug)]
pub enum WriteError {
    MissingLocation,
    InvalidDelay,
    Database(DbFailure),
}

/// Write alongside the cause. Use Duration::ZERO for immediate delivery.
pub async fn enqueue(
    tx: &mut RestaurantTx,
    kind: &str,
    subject_kind: &str,
    subject_id: Uuid,
    delay: Duration,
) -> Result<Uuid, WriteError> {
    let location = tx.location_id().ok_or(WriteError::MissingLocation)?;
    let restaurant = tx.restaurant_id();
    let limit = tx.job_attempts();
    let delay = i64::try_from(delay.as_millis()).map_err(|_| WriteError::InvalidDelay)?;
    sqlx::query_scalar!("INSERT INTO job (restaurant_id,location_id,kind,subject_kind,subject_id,due_at,max_attempts)
        VALUES ($1,$2,$3,$4,$5,statement_timestamp()+$6::bigint * interval '1 millisecond',$7) RETURNING id",
        restaurant,location,kind,subject_kind,subject_id,delay,limit)
        .fetch_one(tx.connection()).await.map_err(|e|WriteError::Database(e.into()))
}

impl Runner {
    pub(super) async fn claim(&self, due: &Due, pass: Pass) -> Result<Option<Claim>, DbFailure> {
        let mut tx = self.db.begin(due.restaurant_id, None).await?;
        if !self.may_start(pass) {
            tx.rollback().await?;
            return Ok(None);
        }
        let claim = sqlx::query_as!(
            Claim,
            r#"UPDATE job SET claim_id=uuidv7(),
            claim_expires_at=clock_timestamp()+$2::bigint * interval '1 millisecond',
            attempts=attempts+1,updated_at=statement_timestamp()
            WHERE id=$1 AND status='pending' AND due_at<=now() AND attempts<max_attempts
              AND (claim_expires_at IS NULL OR claim_expires_at<=now())
            RETURNING claim_id AS "id!", attempts AS attempt, max_attempts AS "limit",
                      location_id AS location, subject_kind, subject_id"#,
            due.job_id,
            self.settings.claim.as_millis() as i64
        )
        .fetch_optional(tx.connection())
        .await?;
        if claim.is_none() {
            let abandoned = sqlx::query_scalar!(
                "UPDATE job SET status='failed',error_note='abandoned',
                claim_id=NULL,claim_expires_at=NULL,updated_at=statement_timestamp()
                WHERE id=$1 AND status='pending' AND due_at<=now() AND attempts=max_attempts
                  AND (claim_expires_at IS NULL OR claim_expires_at<=now()) RETURNING attempts",
                due.job_id
            )
            .fetch_optional(tx.connection())
            .await?;
            tx.commit().await?;
            if let Some(attempt) = abandoned {
                Problem {
                    kind: "abandoned",
                    detail: "none".into(),
                }
                .report(due, attempt, true);
            }
            return Ok(None);
        }
        if !self.may_start(pass) {
            tx.rollback().await?;
            return Ok(None);
        }
        tx.commit().await?;
        Ok(claim)
    }

    pub(super) async fn record(
        &self,
        due: &Due,
        claim: &Claim,
        problem: Option<&Problem>,
    ) -> Result<bool, DbFailure> {
        let mut tx = self
            .db
            .begin(due.restaurant_id, Some(claim.location))
            .await?;
        // Check expiry after acquiring the row lock, even if another transaction
        // held the row until after this claim expired without updating it.
        sqlx::query!("SELECT id FROM job WHERE id=$1 FOR UPDATE", due.job_id)
            .fetch_optional(tx.connection())
            .await?;
        let result = if let Some(problem) = problem {
            sqlx::query!("UPDATE job SET status=CASE WHEN attempts=max_attempts THEN 'failed' ELSE 'pending' END,
                due_at=CASE WHEN attempts=max_attempts THEN due_at ELSE statement_timestamp()
                    + ($3::bigint * attempts) * interval '1 millisecond' END,
                error_note=$4,claim_id=NULL,claim_expires_at=NULL,updated_at=statement_timestamp()
                WHERE id=$1 AND claim_id=$2 AND claim_expires_at>clock_timestamp()",
                due.job_id,claim.id,self.settings.retry.as_millis() as i64,problem.note())
                .execute(tx.connection()).await?
        } else {
            sqlx::query!(
                "UPDATE job SET status='done',error_note=NULL,claim_id=NULL,
                claim_expires_at=NULL,updated_at=statement_timestamp()
                WHERE id=$1 AND claim_id=$2 AND claim_expires_at>clock_timestamp()",
                due.job_id,
                claim.id
            )
            .execute(tx.connection())
            .await?
        };
        tx.commit().await?;
        Ok(result.rows_affected() == 1)
    }
}
