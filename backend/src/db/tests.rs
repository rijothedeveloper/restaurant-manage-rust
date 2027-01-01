use super::{Database, MIGRATIONS, copy::CopyDb};
#[path = "../../tests/support/seed.rs"]
mod seed;
use seed::*;
use sqlx::PgConnection;
use uuid::Uuid;

async fn database() -> (CopyDb, Database) {
    let copy = seeded().await;
    let mut cfg = copy.config();
    cfg.pool_max = 1;
    (copy, Database::new(&cfg, MIGRATIONS))
}

async fn pid(conn: &mut PgConnection) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(conn)
        .await
        .unwrap()
}

async fn visible(conn: &mut PgConnection, restaurant: Option<Uuid>) {
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM restaurant ORDER BY id")
        .fetch_all(&mut *conn)
        .await
        .unwrap();
    assert_eq!(ids, restaurant.as_slice());
    let locations: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM location ORDER BY id")
        .fetch_all(conn)
        .await
        .unwrap();
    let expected: &[Uuid] = match restaurant {
        Some(A) => &[MAIN, ANNEX],
        Some(B) => &[OWL],
        None => &[],
        _ => unreachable!(),
    };
    assert_eq!(locations, expected);
}

async fn clean(db: &Database) -> i32 {
    let mut conn = db.pool.acquire().await.unwrap();
    let empty: bool = sqlx::query_scalar("SELECT current_restaurant() IS NULL")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert!(empty);
    visible(&mut conn, None).await;
    pid(&mut conn).await
}

#[tokio::test]
async fn alternating_restaurants_reuse_prepared_queries() {
    let (_copy, db) = database().await;
    let mut first = None;
    for id in [A, B].into_iter().cycle().take(20) {
        let mut tx = db.begin(id, None).await.unwrap();
        let current = pid(tx.connection()).await;
        assert_eq!(*first.get_or_insert(current), current);
        visible(tx.connection(), Some(id)).await;
        tx.commit().await.unwrap();
    }
}

#[derive(Debug, Clone, Copy)]
enum End {
    Commit,
    Rollback,
    Error,
    Drop,
    Cancel,
}

async fn reuse(end: End) {
    let (copy, db) = database().await;
    let before = clean(&db).await;
    let mut tx = db.begin(A, None).await.unwrap();
    assert_eq!(before, pid(tx.connection()).await);
    visible(tx.connection(), Some(A)).await;
    match end {
        End::Commit => tx.commit().await.unwrap(),
        End::Rollback => tx.rollback().await.unwrap(),
        End::Error => {
            let err = sqlx::query("SELECT 1/0")
                .execute(tx.connection())
                .await
                .unwrap_err();
            assert_eq!(
                err.as_database_error().unwrap().code().as_deref(),
                Some("22012")
            );
            tx.rollback().await.unwrap();
        }
        End::Drop => drop(tx),
        End::Cancel => {
            let mut observer = copy.app().await;
            let request = tokio::spawn(async move {
                sqlx::query("SELECT pg_sleep(1)")
                    .execute(tx.connection())
                    .await
            });
            let sleeping = "SELECT EXISTS(SELECT FROM pg_stat_activity
                WHERE pid=$1 AND wait_event='PgSleep')";
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while !sqlx::query_scalar::<_, bool>(sleeping)
                    .bind(before)
                    .fetch_one(&mut observer)
                    .await
                    .unwrap()
                {
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap();
            request.abort();
            assert!(request.await.unwrap_err().is_cancelled());
        }
    }
    let after = clean(&db).await;
    println!("{end:?} PID {before} -> {after}");
    if !matches!(end, End::Drop | End::Cancel) {
        assert_eq!(before, after);
    }
    let mut tx = db.begin(B, None).await.unwrap();
    assert_eq!(pid(tx.connection()).await, after);
    visible(tx.connection(), Some(B)).await;
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn clean_after_commit() {
    reuse(End::Commit).await
}
#[tokio::test]
async fn clean_after_rollback() {
    reuse(End::Rollback).await
}
#[tokio::test]
async fn clean_after_statement_error() {
    reuse(End::Error).await
}
#[tokio::test]
async fn clean_after_drop() {
    reuse(End::Drop).await
}
#[tokio::test]
async fn clean_after_cancellation() {
    reuse(End::Cancel).await
}

use super::{DbFailure, Step};
use sqlx::Connection;

fn failure(unavailable: bool, detail: &str) -> DbFailure {
    DbFailure {
        unavailable,
        detail: detail.into(),
    }
}

#[test]
fn classification() {
    use Step::*;
    for code in ["08006", "57P01", "57P02", "57P03"] {
        assert_eq!(Statement.code(Some(code)), failure(true, code));
    }
    for code in ["42501", "55000"] {
        assert_eq!(Statement.code(Some(code)), failure(false, code));
    }
    assert_eq!(Acquire.code(Some("28P01")), failure(true, "28P01"));
    for step in [Acquire, Statement] {
        assert_eq!(
            step.classify(sqlx::Error::Io(std::io::Error::other("marker"))),
            failure(true, "io")
        );
        assert_eq!(
            step.classify(sqlx::Error::RowNotFound),
            failure(false, "none")
        );
        assert_eq!(step.code(Some("unsafe")), failure(false, "none"));
    }
    assert_eq!(
        Statement.classify(sqlx::Error::PoolTimedOut),
        failure(false, "none")
    );
}

#[tokio::test]
async fn same_code_different_steps() {
    let (copy, db) = database().await;
    let err = sqlx::query("SELECT lastval()")
        .execute(&db.pool)
        .await
        .unwrap_err();
    assert_eq!(DbFailure::from(err), failure(false, "55000"));
    copy.control("disable");
    assert_eq!(
        db.active_locations().await.unwrap_err(),
        failure(true, "55000")
    );
    assert_eq!(
        db.begin(A, None).await.err().unwrap(),
        failure(true, "55000")
    );
    copy.control("enable");
}

#[tokio::test]
async fn refused_statement() {
    let (_copy, db) = database().await;
    let mut tx = db.begin(A, None).await.unwrap();
    let err = sqlx::query("SELECT * FROM admin_account")
        .execute(tx.connection())
        .await
        .unwrap_err();
    assert_eq!(DbFailure::from(err), failure(false, "42501"));
}

#[tokio::test]
async fn pool_deadline() {
    let copy = CopyDb::new();
    let mut cfg = copy.config();
    cfg.pool_max = 1;
    cfg.acquire_timeout = std::time::Duration::from_millis(500);
    let db = Database::new(&cfg, MIGRATIONS);
    let _held = db.acquire().await.unwrap();
    assert_eq!(
        db.active_locations().await.unwrap_err(),
        failure(true, "pool_timeout")
    );
}

#[tokio::test]
async fn terminated_statement() {
    let (copy, db) = database().await;
    let mut conn = db.acquire().await.unwrap();
    let target = pid(&mut conn).await;
    let mut other = copy.app().await;
    let terminate = async {
        loop {
            let sleeping: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT FROM pg_stat_activity WHERE pid=$1
                 AND datname=current_database() AND wait_event='PgSleep')",
            )
            .bind(target)
            .fetch_one(&mut other)
            .await
            .unwrap();
            if sleeping {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let killed: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
            .bind(target)
            .fetch_one(&mut other)
            .await
            .unwrap();
        assert!(killed);
    };
    let (result, done) = tokio::join!(
        sqlx::query("SELECT pg_sleep(5)").execute(&mut *conn),
        tokio::time::timeout(std::time::Duration::from_secs(4), terminate)
    );
    done.unwrap();
    assert_eq!(DbFailure::from(result.unwrap_err()), failure(true, "57P01"));
}

#[tokio::test]
async fn abandoned_begin() {
    use std::task::Poll;
    let (copy, db) = database().await;
    let mut observer = copy.app().await;
    for stop in 1..=100 {
        let completed = {
            let mut opening = Box::pin(db.begin(A, None));
            let mut polls = 0;
            std::future::poll_fn(|cx| {
                polls += 1;
                match opening.as_mut().poll(cx) {
                    Poll::Ready(result) => {
                        drop(result.unwrap());
                        Poll::Ready(true)
                    }
                    Poll::Pending if polls == stop => Poll::Ready(false),
                    Poll::Pending => Poll::Pending,
                }
            })
            .await
        };
        let mut c = db.acquire().await.unwrap();
        assert!(!c.is_in_transaction());
        let empty: bool =
            sqlx::query_scalar("SELECT coalesce(current_setting('app.restaurant_id',true),'')=''")
                .fetch_one(&mut *c)
                .await
                .unwrap();
        assert!(empty);
        // Cancellation can leave PostgreSQL in a transaction even at SQLx depth zero.
        let state: String = sqlx::query_scalar(
            "SELECT state FROM pg_stat_activity WHERE pid=$1 AND datname=current_database()",
        )
        .bind(pid(&mut c).await)
        .fetch_one(&mut observer)
        .await
        .unwrap();
        assert_eq!(state, "idle", "server state after poll {stop}");
        drop(c);
        let mut next = db.begin(B, None).await.unwrap();
        visible(next.connection(), Some(B)).await;
        next.commit().await.unwrap();
        if completed {
            return;
        }
    }
    panic!("begin never completed")
}

#[tokio::test]
async fn protected_checks_each_physical_session_and_discards_cut_or_incompatible_sessions() {
    use tokio::time::{Duration, Instant};
    let (copy, db) = database().await;
    let mut observer = copy.app().await;
    let mut old = clean(&db).await;
    for mode in [
        "commit",
        "rollback",
        "commit",
        "incompatible",
        "cut",
        "commit",
    ] {
        let deadline = Instant::now() + Duration::from_millis(250);
        if mode == "incompatible" {
            sqlx::query("set transaction_timeout='1min'")
                .execute(&db.pool)
                .await
                .unwrap();
            let e = db.protected(A, MAIN, deadline).await.err().unwrap();
            assert!(e.unavailable());
            assert_eq!(e.detail(), "timeout_setting");
        } else {
            let mut t = db.protected(A, MAIN, deadline).await.unwrap();
            assert_eq!(pid(t.connection()).await, old);
            visible(t.connection(), Some(A)).await;
            match mode {
                "commit" => t.commit().await.unwrap(),
                "rollback" => t.rollback().await.unwrap(),
                _ => {
                    let e = sqlx::query("select pg_sleep(3)")
                        .execute(t.connection())
                        .await
                        .unwrap_err();
                    assert_eq!(
                        e.as_database_error().unwrap().code().as_deref(),
                        Some("25P04")
                    );
                }
            }
        }
        let next = clean(&db).await;
        assert_eq!(db.pool.size(), 1);
        assert_eq!(
            sqlx::query_scalar::<_, String>("show transaction_timeout")
                .fetch_one(&db.pool)
                .await
                .unwrap(),
            "0"
        );
        assert_eq!(old != next, matches!(mode, "incompatible" | "cut"));
        if old != next {
            tokio::time::timeout(Duration::from_secs(2), async {
                while sqlx::query_scalar::<_, bool>(
                    "select exists(select from pg_stat_activity where pid=$1)",
                )
                .bind(old)
                .fetch_one(&mut observer)
                .await
                .unwrap()
                {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
        }
        old = next;
    }
}

#[tokio::test]
async fn overdue_pool_wait_is_unavailable() {
    let copy = seeded().await;
    let mut cfg = copy.config();
    cfg.pool_max = 1;
    cfg.acquire_timeout = std::time::Duration::from_millis(500);
    let db = Database::new(&cfg, MIGRATIONS);
    let held = db.pool.acquire().await.unwrap();
    let error = db
        .overdue(cfg.confirmation_expiry, None)
        .await
        .err()
        .unwrap();
    assert!(error.unavailable());
    assert_eq!(error.detail(), "pool_timeout");
    drop(held);
    assert!(
        db.overdue(cfg.confirmation_expiry, None)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn sweep_find_deadline_is_unavailable() {
    let (copy, db) = database().await;
    let mut cfg = copy.config();
    cfg.sweep_limit = std::time::Duration::from_millis(200);
    let held = db.pool.acquire().await.unwrap();
    let sweep = crate::ordering::recovery::Sweep::new(db, &cfg);
    let error = tokio::time::timeout(std::time::Duration::from_secs(1), sweep.run())
        .await
        .unwrap()
        .unwrap_err();
    assert!(error.unavailable());
    assert_eq!(error.detail(), "pool_timeout");
    drop(held);
    assert!(sweep.run().await.unwrap());
}

#[tokio::test]
async fn protected_pool_wait_uses_remaining_deadline() {
    use tokio::time::{Duration, Instant};
    let (_copy, db) = database().await;
    let mut held = db.pool.acquire().await.unwrap();
    let original = pid(&mut held).await;
    let start = Instant::now();
    let budget = Duration::from_millis(250);
    let error = db.protected(A, MAIN, start + budget).await.err().unwrap();
    // Allow 250 ms of scheduling margin, well below the pool's three seconds.
    assert!((budget..budget + Duration::from_millis(250)).contains(&start.elapsed()));
    assert!(error.unavailable());
    assert_eq!(error.detail(), "pool_timeout");
    drop(held);
    assert_eq!(clean(&db).await, original);
}

#[test]
fn incompatible_detail_is_unavailable_only() {
    for (detail, unavailable, expected) in [
        ("timeout_setting", true, "timeout_setting"),
        ("timeout_setting", false, "none"),
        ("timeout_setting=1", true, "none"),
    ] {
        assert_eq!(
            super::DbFailure {
                unavailable,
                detail: detail.into()
            }
            .detail(),
            expected
        );
    }
}

#[tokio::test]
async fn late_successful_commit_is_unknown_and_discards_the_session() {
    use tokio::time::{Duration, Instant};
    let (_copy, db) = database().await;
    for late in [false, true] {
        let old = clean(&db).await;
        let deadline = Instant::now() + Duration::from_secs(5);
        let tx = db.protected(A, MAIN, deadline).await.unwrap();
        let super::Transaction::Protected(mut guard) = tx.tx else {
            unreachable!()
        };
        // Complete a real commit, then model the response timer expiring
        // before its successful result is observed. No timing race or sleep.
        let result = guard.execute(true).await;
        assert!(result.is_ok());
        let observed = guard.classify_commit(result, if late { Instant::now() } else { deadline });
        assert!(matches!(
            (late, observed),
            (true, super::Commit::Unknown) | (false, super::Commit::Complete(Ok(())))
        ));
        assert_eq!(clean(&db).await != old, late);
    }
}
