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
