use super::*;

#[tokio::test]
async fn database_protections() {
    let (db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    ok(put(&p, CART, &t).json(&one(0, 112))).await;
    ok(put(&p, CART, &t).json(&one(1, 107))).await;
    let mut app = db.app().await;
    assert_eq!(
        scalar::<i64>(&mut app, "select count(*) from quote").await,
        0
    );
    exec(
        &mut app,
        "SET app.restaurant_id='01900000-0000-7000-8000-000000000002'",
    )
    .await;
    assert_eq!(
        scalar::<i64>(&mut app, "select count(*) from quote").await,
        0
    );
    assert_eq!(
        scalar::<i64>(&mut app, "select count(*) from quote_line").await,
        0
    );
    exec(
        &mut app,
        "SET app.restaurant_id='01900000-0000-7000-8000-000000000001'",
    )
    .await;
    assert_eq!(
        scalar::<i64>(&mut app, "select count(*) from quote").await,
        2
    );
    assert_eq!(
        scalar::<i64>(&mut app, "select count(*) from quote_line").await,
        2
    );
    for stmt in [
        "update quote_line set quantity=2",
        "update quote set total_cents=1",
        "delete from quote",
        "delete from quote_line",
        "delete from ordering_session",
    ] {
        denied(&mut app, stmt, "42501").await
    }
    denied(
        &mut c,
        "update quote set status='current' where revision=1",
        "23505",
    )
    .await;
    denied(
        &mut c,
        "update quote set revision=1 where revision=2",
        "23505",
    )
    .await;
    for stmt in [
        "update quote set total_cents=1",
        "update ordering_session set allergy_answer='no'",
        "update ordering_session set wants_texts=true",
        "update ordering_session set contact_number='+10155552671'",
        "update quote_line set quantity=0",
        "update quote set problems='{}'",
        "update quote_line set options='{}'",
    ] {
        denied(&mut c, stmt, "23514").await
    }
    denied(
        &mut c,
        "update quote_line set menu_item_id='01900000-0000-7000-8003-000000000201'",
        "23503",
    )
    .await;
}

// Each clone has one session. A waiter may queue on the row or on the
// transaction that owns it. Observe both via their relation lock.
async fn hold(c: &mut PgConnection) {
    exec(c, "BEGIN").await;
    exec(c, "SELECT id FROM ordering_session FOR UPDATE").await;
}
async fn waiting(c: &mut PgConnection, target: i64) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let n: i64 = scalar(
                c,
                "SELECT count(DISTINCT w.pid) FROM pg_locks w
                JOIN pg_locks t ON t.pid=w.pid
                WHERE NOT w.granted AND w.locktype IN ('tuple','transactionid')
                AND t.database=(SELECT oid FROM pg_database WHERE datname=current_database())
                AND t.relation='ordering_session'::regclass AND t.mode='RowShareLock'",
            )
            .await;
            if n == target {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("session writers did not queue");
}
async fn released(c: &mut PgConnection) {
    let locks: i64 = scalar(
        c,
        "SELECT count(*) FROM pg_locks l JOIN pg_stat_activity a USING(pid)
        WHERE l.database=(SELECT oid FROM pg_database WHERE datname=current_database())
        AND l.relation IN ('ordering_session'::regclass,'quote'::regclass,'quote_line'::regclass)
        AND a.backend_type IS DISTINCT FROM 'autovacuum worker'",
    )
    .await;
    assert_eq!(locks, 0);
}

#[tokio::test]
async fn concurrent_writers() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    for base in 0..=2 {
        hold(&mut c).await;
        let a = tokio::spawn(ok(
            put(&p, CART, &t).json(&cart(base, vec![line(112, 1 + base as i64, &[])]))
        ));
        let other = match base {
            0 => put(&p, CART, &t).json(&one(0, 107)),
            1 => put(&p, CART, &t).json(&cart(1, vec![line(112, 2, &[])])),
            _ => put(&p, DETAILS, &t).json(&json!({"details_version":0,"allergy_answer":"no"})),
        };
        let b = tokio::spawn(ok(other));
        waiting(&mut c, 2).await;
        exec(&mut c, "COMMIT").await;
        let (x, y) = (a.await.unwrap(), b.await.unwrap());
        assert_eq!(x["quote"]["revision"], base + 1);
        if base == 2 {
            assert_eq!(x["outcome"], "priced");
            assert_eq!(y["outcome"], "saved");
            let read = ok(get_session(&p, &t)).await;
            assert_eq!(read["quote"], x["quote"]);
            assert_eq!(read["details"], y["details"]);
        } else {
            assert_eq!(x["quote"], y["quote"]);
            let mut outcomes = [
                x["outcome"].as_str().unwrap(),
                y["outcome"].as_str().unwrap(),
            ];
            outcomes.sort();
            assert_eq!(
                outcomes,
                ["priced", if base == 0 { "stale" } else { "priced" }]
            );
        }
        counts(&mut c, (base + 1).into()).await;
        released(&mut c).await;
    }
}

#[tokio::test]
async fn deactivation_while_waiting() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    let last = used(&mut c).await;
    hold(&mut c).await;
    let a = tokio::spawn(check(put(&p, CART, &t).json(&one(0, 112)), 404, true));
    waiting(&mut c, 1).await;
    exec(
        &mut c,
        "UPDATE location SET status='inactive' WHERE public_code='all-hours'",
    )
    .await;
    exec(&mut c, "COMMIT").await;
    a.await.unwrap();
    counts(&mut c, 0).await;
    assert_eq!(last, used(&mut c).await);
}
