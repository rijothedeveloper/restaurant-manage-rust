use super::*;
use crate::{config::Config, http};
use serde_json::Value;
use sqlx::Row;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use tokio::{
    sync::Notify,
    time::{sleep, timeout},
};

use crate::db::copy::CopyDb;
// db::tests::seed is private to the inherited database tests.
#[expect(
    clippy::duplicate_mod,
    reason = "reuse the same seed fixtures without changing db/tests.rs"
)]
#[path = "../../tests/support/seed.rs"]
mod seed;
use seed::*;

const BOUND: Duration = Duration::from_secs(5);
const MS: fn(u64) -> Duration = Duration::from_millis;

fn scheduled_pass() -> Pass {
    Pass {
        start: Instant::now(),
        from_loop: false,
    }
}

fn runner(cfg: &Config, kinds: Registry) -> Arc<Runner> {
    Runner::new(Database::new(cfg, &[]), cfg.jobs, kinds).unwrap()
}
fn one<F: Future<Output = Result<(), Failure>> + Send + 'static>(
    cfg: &Config,
    f: impl Fn(Job) -> F + Send + Sync + 'static,
) -> Arc<Runner> {
    let mut kinds = Registry::default();
    kinds.register("known", f).unwrap();
    runner(cfg, kinds)
}
async fn tx(r: &Runner) -> RestaurantTx {
    r.db.begin(A, Some(MAIN)).await.unwrap()
}
async fn add(r: &Runner, kind: &str) -> Uuid {
    let mut t = tx(r).await;
    let id = enqueue(&mut t, kind, "subject", Uuid::now_v7(), Duration::ZERO)
        .await
        .unwrap();
    t.commit().await.unwrap();
    id
}
async fn row(r: &Runner, id: Uuid) -> sqlx::postgres::PgRow {
    let mut t = tx(r).await;
    let row = sqlx::query(
        "SELECT *, extract(epoch from due_at-updated_at)::bigint AS delay FROM job WHERE id=$1",
    )
    .bind(id)
    .fetch_one(t.connection())
    .await
    .unwrap();
    t.commit().await.unwrap();
    row
}
async fn state(r: &Runner, id: Uuid, status: &str, attempt: i32, note: Option<&str>) {
    let a = row(r, id).await;
    assert_eq!(a.get::<&str, _>("status"), status);
    assert_eq!(a.get::<i32, _>("attempts"), attempt);
    assert_eq!(a.get::<Option<&str>, _>("error_note"), note);
    assert_eq!(a.get::<Option<Uuid>, _>("claim_id"), None);
}
async fn expire(r: &Runner, id: Uuid) {
    let mut t = tx(r).await;
    sqlx::query("UPDATE job SET claim_expires_at=now()-interval '1 second' WHERE id=$1")
        .bind(id)
        .execute(t.connection())
        .await
        .unwrap();
    t.commit().await.unwrap();
}

#[tokio::test]
async fn writes_are_atomic_scoped_and_use_configured_limit() {
    let copy = seeded().await;
    let mut cfg = copy.config();
    cfg.jobs.max_attempts = 7;
    let r = one(&cfg, |_| async { Ok(()) });
    let id = add(&r, "known").await;
    state(&r, id, "pending", 0, None).await;
    let a = row(&r, id).await;
    assert_eq!(a.get::<Uuid, _>("restaurant_id"), A);
    assert_eq!(a.get::<Uuid, _>("location_id"), MAIN);
    assert_eq!(a.get::<i32, _>("max_attempts"), 7);
    let mut t = tx(&r).await;
    enqueue(&mut t, "known", "subject", id, Duration::ZERO)
        .await
        .unwrap();
    t.rollback().await.unwrap();
    let mut t = r.db.begin(A, None).await.unwrap();
    assert!(matches!(
        enqueue(&mut t, "known", "subject", id, Duration::ZERO).await,
        Err(WriteError::MissingLocation)
    ));
    t.commit().await.unwrap();
    let mut t = tx(&r).await;
    assert_eq!(
        sqlx::query_scalar::<_, i64>("select count(*) from job")
            .fetch_one(t.connection())
            .await
            .unwrap(),
        1
    );
    enqueue(&mut t, "known", "subject", id, BOUND * 60)
        .await
        .unwrap();
    t.commit().await.unwrap();
    let mut due = r.find().await.unwrap();
    assert_eq!(due.len(), 1);
    let mut job = due.pop().unwrap();
    assert_eq!(job.job_id, id);
    job.restaurant_id = B;
    assert!(r.claim(&job, scheduled_pass()).await.unwrap().is_none());
    job.restaurant_id = A;
    assert!(r.claim(&job, scheduled_pass()).await.unwrap().is_some());
    assert!(r.find().await.unwrap().is_empty());
}

#[tokio::test]
async fn handle_sees_only_its_restaurant() {
    let copy = seeded().await;
    let r = one(&copy.config(), |mut job| async move {
        assert_eq!((job.restaurant_id, job.location_id), (A, MAIN));
        assert_eq!(job.subject_kind, "subject");
        for _ in 0..2 {
            let mut t = job.handle.begin().await.unwrap();
            assert_eq!((t.restaurant_id(), t.location_id()), (A, Some(MAIN)));
            assert_eq!(
                sqlx::query_scalar::<_, Uuid>("SELECT id FROM location ORDER BY id")
                    .fetch_all(t.connection())
                    .await
                    .unwrap(),
                [MAIN, ANNEX]
            );
            assert_eq!(
                sqlx::query_scalar::<_, Uuid>("SELECT subject_id FROM job")
                    .fetch_all(t.connection())
                    .await
                    .unwrap(),
                [job.subject_id]
            );
            t.commit().await.unwrap();
        }
        Ok(())
    });
    let mut b = r.db.begin(B, Some(OWL)).await.unwrap();
    enqueue(&mut b, "other", "subject", B, Duration::ZERO)
        .await
        .unwrap();
    b.commit().await.unwrap();
    let id = add(&r, "known").await;
    assert_eq!(
        r.db.due_jobs(&["other".into(), "known".into()])
            .await
            .unwrap()
            .len(),
        2
    );
    r.tick().await.unwrap();
    state(&r, id, "done", 1, None).await;
}

#[tokio::test]
async fn known_before_limit_and_oldest_first() {
    let copy = seeded().await;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let list = seen.clone();
    let r = one(&copy.config(), move |job| {
        list.lock().unwrap().push(job.id);
        async { Ok(()) }
    });
    let mut t = tx(&r).await;
    let mut ids = vec![];
    for i in 0..201 {
        let kind = if i < 100 { "other" } else { "known" };
        let id = enqueue(&mut t, kind, "subject", A, Duration::ZERO)
            .await
            .unwrap();
        if i >= 100 {
            ids.push(id);
        }
    }
    // Reverse the known rows' due order relative to insertion and UUID order.
    sqlx::query("UPDATE job SET due_at=now()-interval '1 day' WHERE kind='other'")
        .execute(t.connection())
        .await
        .unwrap();
    sqlx::query(
        "UPDATE job SET due_at=now()-array_position($1,id)*interval '1 second' WHERE kind='known'",
    )
    .bind(&ids)
    .execute(t.connection())
    .await
    .unwrap();
    t.commit().await.unwrap();
    ids.reverse();
    r.tick().await.unwrap();
    assert_eq!(*seen.lock().unwrap(), ids[..100]);
    r.tick().await.unwrap();
    assert_eq!(*seen.lock().unwrap(), ids);
    assert!(r.find().await.unwrap().is_empty());
    let mut t = tx(&r).await;
    assert_eq!(sqlx::query_scalar::<_,i64>("select count(*) from job where kind='other' and attempts=0 and status='pending' and claim_id is null").fetch_one(t.connection()).await.unwrap(),100);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn competing_claims_after_both_finds() {
    let copy = seeded().await;
    let count = Arc::new(AtomicUsize::new(0));
    let release = Arc::new(Notify::new());
    let make = || {
        let hold = release.clone();
        let n = count.clone();
        one(&copy.config(), move |_| {
            n.fetch_add(1, SeqCst);
            let hold = hold.clone();
            async move {
                hold.notified().await;
                Ok(())
            }
        })
    };
    let a = make();
    let b = make();
    for attempts in [1, 2] {
        for _ in 0..25 {
            count.store(0, SeqCst);
            let id = add(&a, "known").await;
            if attempts == 2 {
                let due = a.find().await.unwrap().pop().unwrap();
                a.claim(&due, scheduled_pass()).await.unwrap().unwrap();
                expire(&a, id).await;
            }
            let (x, y) = tokio::try_join!(a.find(), b.find()).unwrap();
            assert_eq!((x[0].job_id, y[0].job_id), (id, id));
            // Hold the winner in its handler until the competing claim returns.
            // Otherwise even a broken claim can lose to status = 'done'.
            let mut race = JoinSet::new();
            for (r, mut jobs) in [(a.clone(), x), (b.clone(), y)] {
                race.spawn(async move {
                    r.process(jobs.pop().unwrap(), scheduled_pass())
                        .await
                        .unwrap()
                });
            }
            timeout(BOUND, race.join_next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            release.notify_one();
            timeout(BOUND, race.join_next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert_eq!(count.load(SeqCst), 1);
            state(&a, id, "done", attempts, None).await;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stale_success_and_failure_cannot_replace_new_claim() {
    let copy = seeded().await;
    for fail in [false, true] {
        let entered = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let (start, end) = (entered.clone(), release.clone());
        let first = one(&copy.config(), move |_| {
            let end = end.clone();
            start.notify_one();
            async move {
                end.notified().await;
                if fail {
                    Err(Failure::Code("late"))
                } else {
                    Ok(())
                }
            }
        });
        let second = one(&copy.config(), |_| async { Ok(()) });
        for _ in 0..if fail { 1 } else { 25 } {
            let id = add(&first, "known").await;
            let old = first.clone();
            let running = tokio::spawn(async move { old.tick().await.unwrap() });
            timeout(BOUND, entered.notified()).await.unwrap();
            let original = row(&first, id).await.get::<Uuid, _>("claim_id");
            expire(&second, id).await;
            let due = second.find().await.unwrap().pop().unwrap();
            let claim = second.claim(&due, scheduled_pass()).await.unwrap().unwrap();
            assert_ne!(original, claim.id);
            release.notify_one();
            timeout(BOUND, running).await.unwrap().unwrap();
            assert_eq!(row(&second, id).await.get::<Uuid, _>("claim_id"), claim.id);
            assert!(second.record(&due, &claim, None).await.unwrap());
            state(&second, id, "done", 2, None).await;
        }
    }
}

#[tokio::test]
async fn retries_release_claim_and_stop_after_five() {
    let copy = seeded().await;
    let count = Arc::new(AtomicUsize::new(0));
    let n = count.clone();
    let r = one(&copy.config(), move |_| {
        n.fetch_add(1, SeqCst);
        async { Err(Failure::Code("fixed")) }
    });
    let id = add(&r, "known").await;
    for attempt in 1..=5 {
        r.tick().await.unwrap();
        state(
            &r,
            id,
            if attempt == 5 { "failed" } else { "pending" },
            attempt,
            Some("error:fixed"),
        )
        .await;
        assert!(r.find().await.unwrap().is_empty());
        if attempt < 5 {
            assert_eq!(
                row(&r, id).await.get::<i64, _>("delay"),
                30 * i64::from(attempt)
            );
            copy.fixture("UPDATE job SET due_at=now()").await;
        }
    }
    r.tick().await.unwrap();
    assert_eq!(count.load(SeqCst), 5);
}

#[tokio::test]
async fn expired_fifth_claim_is_abandoned_without_running() {
    let copy = seeded().await;
    let r = one(&copy.config(), |_| async { panic!("unexpected run") });
    let id = add(&r, "known").await;
    copy.fixture("UPDATE job SET attempts=4").await;
    let due = r.find().await.unwrap().pop().unwrap();
    let claim = r.claim(&due, scheduled_pass()).await.unwrap().unwrap();
    assert_eq!(claim.attempt, 5);
    expire(&r, id).await;
    assert!(!r.record(&due, &claim, None).await.unwrap());
    r.tick().await.unwrap();
    state(&r, id, "failed", 5, Some("abandoned")).await;
    assert!(r.find().await.unwrap().is_empty());
}

#[tokio::test]
async fn job_constraints_reject_invalid_rows() {
    let copy = seeded().await;
    let r = runner(&copy.config(), Registry::default());
    add(&r, "known").await;
    use serde_json::json;
    let expiry = "2030-01-01T00:00:00Z";
    for change in [
        json!({"error_note":"raw text"}),
        json!({"error_note":"error:Bad"}),
        json!({"kind":"1bad"}),
        json!({"subject_kind":"bad-name"}),
        json!({"claim_id":A.to_string()}),
        json!({"claim_expires_at":expiry}),
        json!({"status":"done","claim_id":A.to_string(),"claim_expires_at":expiry}),
        json!({"status":"failed","claim_id":A.to_string(),"claim_expires_at":expiry}),
        json!({"attempts":6}),
        json!({"max_attempts":101}),
        json!({"location_id":OWL.to_string()}),
    ] {
        let mut t = tx(&r).await;
        // Exercise INSERT constraints as ls_app even for immutable columns.
        let err = sqlx::query(
            "INSERT INTO job SELECT (jsonb_populate_record(j,
            $1::text::jsonb || jsonb_build_object('id',uuidv7()))).* FROM job j",
        )
        .bind(change.to_string())
        .execute(t.connection())
        .await
        .unwrap_err();
        assert_eq!(
            err.as_database_error().unwrap().code().as_deref(),
            Some(if change.get("location_id").is_some() {
                "23503"
            } else {
                "23514"
            }),
            "{change}"
        );
    }
}

mod routes;

#[test]
fn registry_refuses_duplicate_and_invalid_names() {
    let mut kinds = Registry::default();
    kinds.register("once", |_| async { Ok(()) }).unwrap();
    for name in ["once", "", "UPPER", "1bad", "bad-name", &"a".repeat(41)] {
        assert!(kinds.register(name, |_| async { Ok(()) }).is_err());
    }
}

#[tokio::test]
async fn invalid_run_limits_are_rejected() {
    let copy = CopyDb::new();
    let mut cfg = copy.config();
    for limit in [cfg.jobs.claim, cfg.jobs.claim + MS(1)] {
        cfg.jobs.run_limit = limit;
        assert!(Runner::new(Database::new(&cfg, &[]), cfg.jobs, Registry::default()).is_err());
    }
}

#[tokio::test]
async fn timeout_joins_and_rolls_back_before_next_job() {
    let copy = seeded().await;
    let mut cfg = copy.config();
    cfg.jobs.run_limit = MS(120);
    cfg.pool_max = 1;
    let mut kinds = Registry::default();
    let held = Arc::new(AtomicUsize::new(0));
    let counter = held.clone();
    kinds
        .register("wait", move |mut job| {
            let counter = counter.clone();
            async move {
                let mut t = job.handle.begin().await?;
                enqueue(&mut t, "extra", "subject", A, Duration::ZERO)
                    .await
                    .unwrap();
                counter.store(1, SeqCst);
                std::future::pending::<()>().await;
                t.commit().await.unwrap();
                Ok(())
            }
        })
        .unwrap();
    kinds.register("next", |_| async { Ok(()) }).unwrap();
    let r = runner(&cfg, kinds);
    let id = add(&r, "wait").await;
    let next = add(&r, "next").await;
    timeout(BOUND, r.tick()).await.unwrap().unwrap();
    assert_eq!(held.load(SeqCst), 1);
    state(&r, id, "pending", 1, Some("timeout")).await;
    state(&r, next, "done", 1, None).await;
    assert!(r.db.due_jobs(&["extra".into()]).await.unwrap().is_empty());
}

#[tokio::test]
async fn pass_limit_leaves_work_for_next_pass() {
    let copy = seeded().await;
    let mut cfg = copy.config();
    cfg.jobs.pass_limit = MS(100);
    let r = one(&cfg, |_| async {
        sleep(MS(150)).await;
        Ok(())
    });
    let first = add(&r, "known").await;
    let next = add(&r, "known").await;
    r.tick().await.unwrap();
    state(&r, first, "done", 1, None).await;
    state(&r, next, "pending", 0, None).await;
    r.tick().await.unwrap();
    state(&r, next, "done", 1, None).await;
}

#[tokio::test]
async fn loop_rechecks_window_between_jobs() {
    let copy = seeded().await;
    let mut cfg = copy.config();
    cfg.jobs.window = MS(300);
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (start, end) = (entered.clone(), release.clone());
    let r = one(&cfg, move |job| {
        let (start, end) = (start.clone(), end.clone());
        async move {
            if job.subject_id == A {
                start.notify_one();
                end.notified().await;
            }
            Ok(())
        }
    });
    r.tick().await.unwrap();
    let mut t = tx(&r).await;
    let first = enqueue(&mut t, "known", "subject", A, Duration::ZERO)
        .await
        .unwrap();
    t.commit().await.unwrap();
    let later = add(&r, "known").await;
    let worker = r.clone();
    let pass = tokio::spawn(async move { worker.pass(true).await.unwrap() });
    timeout(BOUND, entered.notified()).await.unwrap();
    sleep(cfg.jobs.window).await;
    release.notify_one();
    timeout(BOUND, pass).await.unwrap().unwrap();
    state(&r, first, "done", 1, None).await;
    state(&r, later, "pending", 0, None).await;
    r.tick().await.unwrap();
    state(&r, later, "done", 1, None).await;
}

#[tokio::test]
async fn commit_crossing_pass_deadline_runs_only_the_committed_job() {
    let copy = seeded().await;
    // Delay only the first claim's COMMIT, after its UPDATE has returned.
    copy.fixture(
        "CREATE FUNCTION slow_commit() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN PERFORM pg_sleep(0.35); RETURN NULL; END $$;
        CREATE CONSTRAINT TRIGGER slow_claim AFTER UPDATE ON job
        DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
        WHEN (NEW.attempts = 1 AND OLD.attempts = 0)
        EXECUTE FUNCTION slow_commit()",
    )
    .await;
    let mut cfg = copy.config();
    cfg.jobs.pass_limit = MS(200);
    let runs = Arc::new(AtomicUsize::new(0));
    let count = runs.clone();
    let r = one(&cfg, move |_| {
        count.fetch_add(1, SeqCst);
        async { Ok(()) }
    });
    let first = add(&r, "known").await;
    let later = add(&r, "known").await;
    timeout(BOUND, r.tick()).await.unwrap().unwrap();
    assert_eq!(runs.load(SeqCst), 1);
    state(&r, first, "done", 1, None).await;
    state(&r, later, "pending", 0, None).await;

    timeout(BOUND, r.tick()).await.unwrap().unwrap();
    assert_eq!(runs.load(SeqCst), 2);
    state(&r, later, "done", 1, None).await;
}

#[tokio::test]
async fn stale_finder_and_late_failure_respect_the_fifth_claim() {
    let copy = seeded().await;
    let first = one(&copy.config(), |_| async { Ok(()) });
    let second = one(&copy.config(), |_| async { Ok(()) });
    let id = add(&first, "known").await;
    copy.fixture("update job set attempts=4").await;
    let due = second.find().await.unwrap().pop().unwrap();
    let claim = first.claim(&due, scheduled_pass()).await.unwrap().unwrap();
    assert!(
        second
            .claim(&due, scheduled_pass())
            .await
            .unwrap()
            .is_none()
    );
    let a = row(&first, id).await;
    assert_eq!(a.get::<i32, _>("attempts"), 5);
    assert_eq!(a.get::<&str, _>("status"), "pending");
    assert_eq!(a.get::<Option<&str>, _>("error_note"), None);
    assert_eq!(row(&first, id).await.get::<Uuid, _>("claim_id"), claim.id);
    expire(&first, id).await;
    let problem = Problem {
        kind: "error",
        detail: "cannot_decide".into(),
    };
    assert!(!first.record(&due, &claim, Some(&problem)).await.unwrap());
    let a = row(&first, id).await;
    assert_eq!(a.get::<i32, _>("attempts"), 5);
    assert_eq!(a.get::<&str, _>("status"), "pending");
    assert_eq!(a.get::<Option<&str>, _>("error_note"), None);
    assert_eq!(row(&first, id).await.get::<Uuid, _>("claim_id"), claim.id);
}
