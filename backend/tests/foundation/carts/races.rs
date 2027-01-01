use super::*;

const SESSION: &str = "select id from ordering_session for update";
const LOCATION: &str = "select location_id from location_ordering_state for update";

// Hold the contested row in a separate transaction until every available
// worker queues. PostgreSQL queues waiters on tuples and transaction IDs.
async fn race(
    c: &mut PgConnection,
    hold: &'static str,
    requests: Vec<RequestBuilder>,
    deactivate: bool,
) -> Vec<(u16, Value)> {
    exec(c, "begin").await;
    exec(c, hold).await;
    let n = requests.len().min(10) as i64;
    let handles: Vec<_> = requests
        .into_iter()
        .map(|r| {
            tokio::spawn(async move {
                let res = r.send().await.unwrap();
                let status = res.status().as_u16();
                assert!(matches!(status, 200 | 404 | 429));
                assert_eq!(res.headers()["cache-control"], "no-store");
                assert_eq!(res.headers()["access-control-allow-credentials"], "true");
                let v: Value = res.json().await.unwrap();
                if status == 429 {
                    assert_eq!(v["error"]["code"], "rate_limited")
                }
                (status, v)
            })
        })
        .collect();
    tokio::time::timeout(Duration::from_secs(5),async{
 loop{
 let count:i64=sqlx::query_scalar("select count(distinct w.pid) from pg_locks w join pg_locks t on t.pid=w.pid
 where not w.granted and w.locktype in ('tuple','transactionid') and t.database=(select oid from pg_database where datname=current_database())
 and t.relation=$1::text::regclass and t.mode=any($2::text[])")
 .bind(if hold==SESSION{"ordering_session"}else{"location_ordering_state"})
 .bind(if hold==STATE{vec!["RowExclusiveLock"]}else{vec!["RowShareLock"]})
 .fetch_one(&mut *c).await.unwrap();
 if count==n{break}
 tokio::task::yield_now().await;
 }
 }).await.expect("requests did not queue at the required lock");
    if deactivate {
        exec(
            c,
            "update location set status='inactive' where public_code='all-hours'",
        )
        .await
    }
    let before: chrono::DateTime<chrono::Utc> = scalar(c, "select clock_timestamp()").await;
    exec(c, "commit").await;
    let mut replies = vec![];
    for h in handles {
        replies.push(h.await.unwrap())
    }
    if hold == LOCATION && n == 8 && replies.iter().all(|(s, _)| *s == 200) {
        assert_eq!(
            sqlx::query_scalar::<_, i64>(
                "select count(*) from customer_order where accepted_at>$1"
            )
            .bind(before)
            .fetch_one(&mut *c)
            .await
            .unwrap(),
            8
        );
    }
    assert_eq!(scalar::<i64>(c,"select count(*) from pg_locks l join pg_stat_activity a using(pid) where l.database=(select oid from pg_database where datname=current_database()) and l.relation in ('ordering_session'::regclass,'quote'::regclass,'quote_line'::regclass,'customer_order'::regclass,'order_line'::regclass,'order_event'::regclass,'location_ordering_state'::regclass) and a.backend_type is distinct from 'autovacuum worker'").await,0);
    replies
}
async fn sequence(c: &mut PgConnection, n: i64) {
    assert_eq!(
        scalar::<i64>(c, "select count(*) from customer_order").await,
        n
    );
    assert!(scalar::<bool>(c,"select not exists(select from customer_order group by location_id,business_date having min(order_number)<>1 or max(order_number)<>count(*) or count(distinct order_number)<>count(*))").await);
}
#[tokio::test]
async fn session_races() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    for mode in 0..4 {
        for i in 0..10 {
            let t = ready(&p, mode * 10 + i).await;
            let late =
                || put(&p, DETAILS, &t).json(&json!({"details_version":1,"allergy_answer":"yes"}));
            let first = if mode == 3 {
                ok(send(&p, &t)).await;
                late()
            } else {
                send(&p, &t)
            };
            let second = match mode {
                0 => put(&p, CART, &t).json(&one(1, 112)),
                1 => put(&p, DETAILS, &t).json(
                    &json!({"details_version":1,"pickup_name":"After","contact_number":PHONE}),
                ),
                _ => late(),
            };
            let before = changes(&mut c).await;
            let out = race(&mut c, SESSION, vec![first, second], false).await;
            assert!(out.iter().all(|(s, _)| *s == 200));
            let (a, b) = (&out[0].1, &out[1].1);
            let s = ok(get_session(&p, &t)).await;
            if mode == 3 || a["outcome"] == "accepted" {
                assert_eq!(b["outcome"], "locked");
                assert_eq!(s["last_outcome"]["outcome"], "accepted");
                assert_eq!(s["quote"]["revision"], 1);
                assert_eq!(s["details"]["pickup_name"], NAME);
                assert_eq!(s["details"]["allergy_answer"], "no");
                if mode >= 2 {
                    assert_eq!(b["allergy_alert"], true);
                    assert_eq!(s["notices"][0]["kind"], "allergy_alert");
                    if mode == 3 {
                        assert_eq!(a["allergy_alert"], true)
                    }
                }
                assert_eq!(
                    changes(&mut c).await,
                    before + if mode == 2 { 2 } else { 1 }
                );
            } else {
                assert_eq!(a["outcome"], "reconfirm");
                assert_eq!(
                    a["changed"],
                    if mode == 0 {
                        json!(["revision"])
                    } else {
                        json!(["details"])
                    }
                );
                assert_eq!(b["outcome"], if mode == 0 { "priced" } else { "saved" });
                assert!(s["last_outcome"].is_null());
                assert_eq!(changes(&mut c).await, before);
            }
            assert!(scalar::<bool>(&mut c,"select not exists(select from customer_order o join quote q on q.id=o.quote_id join ordering_session s on s.id=q.ordering_session_id
 where q.revision<>1 or q.status<>'accepted' or o.pickup_name<>'TestMarkerEight' or o.contact_number<>s.contact_number or s.allergy_answer<>'no' or o.version<> (select count(*) from order_event where order_id=o.id)
 or not exists(select from order_line l join quote_line ql on ql.quote_id=q.id where l.order_id=o.id and to_jsonb(l)-'id'-'order_id'=to_jsonb(ql)-'id'-'quote_id'))").await);
        }
    }
}
async fn batch(p: &Process, count: i32, base: i32, same: bool) -> Vec<RequestBuilder> {
    let mut reqs = vec![];
    for i in 0..count {
        reqs.push(send(p, &ready(p, if same { base } else { base + i }).await))
    }
    reqs
}
#[tokio::test]
async fn location_races_and_clock() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    exec(&mut c, STATE).await;
    for i in 0..10 {
        let out = race(&mut c, LOCATION, batch(&p, 8, i * 10, false).await, false).await;
        assert!(
            out.iter()
                .all(|(s, v)| *s == 200 && v["outcome"] == "accepted")
        );
        sequence(&mut c, i64::from(i + 1) * 8).await;
        let req = send(&p, &ready(&p, 100 + i).await);
        let before = all_rows(&mut c).await;
        assert_eq!(race(&mut c, LOCATION, vec![req], true).await[0].0, 404);
        assert!(before == all_rows(&mut c).await);
        exec(
            &mut c,
            "update location set status='active' where public_code='all-hours'",
        )
        .await;
    }
}
#[tokio::test]
async fn first_use_and_new_day() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let out = race(&mut c, STATE, batch(&p, 2, 10, false).await, false).await;
    assert!(
        out.iter()
            .all(|(s, v)| *s == 200 && v["outcome"] == "accepted")
    );
    assert_eq!(
        scalar::<i64>(&mut c, "select count(*) from location_ordering_state").await,
        1
    );
    ok(send(&p, &ready(&p, 12).await)).await;
    sequence(&mut c, 3).await;
    exec(
        &mut c,
        "update customer_order set business_date=business_date-7",
    )
    .await;
    exec(
        &mut c,
        "update location_ordering_state set order_counter_date=order_counter_date-7",
    )
    .await;
    assert_eq!(
        ok(send(&p, &ready(&p, 13).await)).await["order"]["number"],
        "001"
    );
    sequence(&mut c, 4).await;
}
pub(super) async fn limited(req: RequestBuilder, c: &mut PgConnection) {
    let b = all_rows(c).await;
    let (h, v) = check(req, 429, true).await;
    assert!(!h.contains_key("retry-after"));
    assert_eq!(v["error"]["message"], "Too many requests.");
    assert_eq!(v["error"]["fields"], json!([]));
    assert!(b == all_rows(c).await);
}
#[tokio::test]
async fn twenty_repeats_charge_once() {
    for by_number in [true, false] {
        for control in [false, true] {
            let mut settings = vec![(GENERAL, HIGH)];
            if control {
                settings.push((if by_number { NUMBER } else { ADDRESS }, HIGH))
            }
            let (db, p, mut c) = setup(&settings).await;
            db.fixture(include_str!("../../../../dev/hours.sql")).await;
            let t = ready(&p, 0).await;
            let out = race(
                &mut c,
                SESSION,
                (0..20).map(|_| send(&p, &t)).collect(),
                false,
            )
            .await;
            assert!(
                out.iter()
                    .all(|(s, v)| *s == 200 && v == &out[0].1 && v["order"]["number"] == "001")
            );
            sequence(&mut c, 1).await;
            for i in 1..=if by_number { 5 } else { 10 } {
                let req = send(&p, &ready(&p, if by_number { 0 } else { i }).await);
                if !control && i == if by_number { 5 } else { 10 } {
                    limited(req, &mut c).await
                } else {
                    assert_eq!(ok(req).await["outcome"], "accepted")
                }
            }
            if by_number {
                assert_eq!(
                    ok(send(&p, &ready(&p, 21).await)).await["outcome"],
                    "accepted"
                )
            }
            logs(p, 0);
        }
    }
}
#[tokio::test]
async fn simultaneous_limits_and_sliding_window() {
    for (address, number, same, control) in [
        ("5", HIGH, false, false),
        (HIGH, HIGH, false, true),
        (HIGH, "5", true, false),
        (HIGH, HIGH, true, true),
    ] {
        let (_db, p, mut c) = lab(address, number).await;
        exec(&mut c, STATE).await;
        let out = race(&mut c, LOCATION, batch(&p, 8, 42, same).await, false).await;
        let expected = if control { 8 } else { 5 };
        assert_eq!(
            out.iter()
                .filter(|(_, v)| v["outcome"] == "accepted")
                .count(),
            expected
        );
        assert_eq!(out.iter().filter(|(s, _)| *s == 429).count(), 8 - expected);
        sequence(&mut c, expected as i64).await;
        assert_eq!(changes(&mut c).await, expected as i64);
        if same {
            for _ in 0..10 {
                let next = ready(&p, 42).await;
                if control {
                    assert_eq!(ok(send(&p, &next)).await["outcome"], "accepted");
                } else {
                    limited(send(&p, &next), &mut c).await
                }
            }
            assert_eq!(
                scalar::<i64>(
                    &mut c,
                    "select count(*) from quote where outcome is not null"
                )
                .await,
                if control { 18 } else { 5 }
            );
            exec(&mut c,"update quote set decided_at=decided_at-interval '11 minutes',first_confirmed_at=first_confirmed_at-interval '11 minutes' where id=(select id from quote where outcome is not null limit 1)").await;
            assert_eq!(
                ok(send(&p, &ready(&p, 42).await)).await["outcome"],
                "accepted"
            );
        }
    }
}

#[tokio::test]
async fn number_refusals_leave_the_sixth_address_slot_free() {
    for number in ["5", HIGH] {
        let (_db, p, mut c) = lab("6", number).await;
        for _ in 0..5 {
            assert_eq!(
                ok(send(&p, &ready(&p, 42).await)).await["outcome"],
                "accepted"
            );
        }
        let pending = ready(&p, 42).await;
        for _ in 0..10 {
            if number == HIGH {
                assert_eq!(ok(send(&p, &pending)).await["outcome"], "accepted");
            } else {
                limited(send(&p, &pending), &mut c).await;
            }
        }
        if number == "5" {
            assert_eq!(
                ok(send(&p, &ready(&p, 43).await)).await["outcome"],
                "accepted"
            );
        }
        sequence(&mut c, 6).await;
    }
}

#[tokio::test]
async fn only_new_final_outcomes_count() {
    for by_number in [true, false] {
        for control in [false, true] {
            let (a, n) = match (control, by_number) {
                (true, _) => (HIGH, HIGH),
                (_, true) => (HIGH, "5"),
                _ => ("10", HIGH),
            };
            let (_db, p, mut c) = lab(a, n).await;
            let accepted = ready(&p, 1).await;
            let refused = prepared(&p, ALL, one(0, 105), 1, "uncertain").await;
            let pending = ready(&p, 1).await;
            let empty = start(&p, ALL, "").await.0;
            let order = ok(send(&p, &accepted)).await;
            let staff = ok(send(&p, &refused)).await;
            assert_eq!(order["outcome"], "accepted");
            assert_eq!(staff["reason"], "allergy");
            for _ in 0..20 {
                assert_eq!(ok(send(&p, &accepted)).await, order);
                assert_eq!(ok(send(&p, &refused)).await, staff);
                assert_eq!(ok(send(&p, &empty)).await["outcome"], "incomplete");
                assert_eq!(
                    ok(confirm_at(&p, ALL, &pending, 2, 1)).await["outcome"],
                    "reconfirm"
                );
            }
            assert_eq!(changes(&mut c).await, 2);
            let limit = if by_number { 5 } else { 10 };
            for _ in 2..limit {
                assert_eq!(
                    ok(send(&p, &ready(&p, 1).await)).await["outcome"],
                    "accepted"
                )
            }
            if control {
                ok(send(&p, &pending)).await;
            } else {
                limited(send(&p, &pending), &mut c).await;
            }
            logs(p, 0)
        }
    }
}

#[tokio::test]
async fn number_limit_is_local_within_one_restaurant() {
    let (db, p, mut c) = setup(&[(GENERAL, HIGH), (ADDRESS, HIGH)]).await;
    db.fixture(include_str!("../../../../dev/hours.sql")).await;
    // Both locations are visible under the same restaurant's row policy.
    // Only one may be active at a time.
    exec(
        &mut c,
        "update location set status='inactive' where public_code='all-hours'",
    )
    .await;
    exec(
        &mut c,
        "update location set status='active' where public_code='annex'",
    )
    .await;
    for _ in 0..5 {
        let t = prepared(&p, "annex", cart(0, vec![line(401, 1, &[401])]), 1, "yes").await;
        assert_eq!(
            ok(confirm_at(&p, "annex", &t, 1, 1)).await,
            json!({"outcome":"needs_staff","reason":"allergy"})
        );
    }
    assert_eq!(
        scalar::<i64>(
            &mut c,
            "select count(*) from quote q
        join location a on a.id=q.location_id
        join location b on b.restaurant_id=a.restaurant_id
        where a.public_code='annex' and b.public_code='all-hours'
        and q.decided_contact_number='+14155550001' and q.decided_at>now()-interval '10 minutes'"
        )
        .await,
        5
    );
    exec(
        &mut c,
        "update location set status='inactive' where public_code='annex'",
    )
    .await;
    exec(
        &mut c,
        "update location set status='active' where public_code='all-hours'",
    )
    .await;
    assert_eq!(
        ok(send(&p, &ready(&p, 1).await)).await["outcome"],
        "accepted"
    );
}

#[tokio::test]
async fn recorded_number_and_location_scope() {
    for control in [false, true] {
        let (_db, p, mut c) = lab(HIGH, if control { HIGH } else { "5" }).await;
        hours(&mut c, OPEN).await;
        for _ in 0..5 {
            let t = prepared(&p, "night-owl", one(0, 203), 1, "yes").await;
            assert_eq!(
                ok(confirm_at(&p, "night-owl", &t, 1, 1)).await["outcome"],
                "needs_staff"
            );
        }
        for _ in 0..5 {
            let t = prepared(&p, ALL, one(0, 105), 1, "yes").await;
            assert_eq!(ok(send(&p, &t)).await["outcome"], "needs_staff");
            assert_eq!(
                ok(put(&p, DETAILS, &t).json(&json!({"details_version":1,"contact_number":PHONE})))
                    .await["outcome"],
                "saved"
            );
        }
        assert_eq!(
            scalar::<i64>(
                &mut c,
                "select count(*) from quote where decided_contact_number='+14155550001'"
            )
            .await,
            10
        );
        let sixth = ready(&p, 1).await;
        if control {
            ok(send(&p, &sixth)).await;
        } else {
            limited(send(&p, &sixth), &mut c).await;
        }
        assert_eq!(
            ok(send(&p, &ready(&p, 2671).await)).await["outcome"],
            "accepted"
        );
        exec(&mut c,"update quote set decided_at=decided_at-interval '11 minutes' where location_id=(select id from location where public_code='all-hours')").await;
        assert_eq!(ok(send(&p, &sixth)).await["outcome"], "accepted");
    }
}
#[tokio::test]
async fn general_limit_precedes_confirmation() {
    for general in ["60", HIGH] {
        let mut options = vec![(ADDRESS, HIGH), (NUMBER, HIGH)];
        if general == HIGH {
            options.push((GENERAL, HIGH))
        }
        let (db, p, mut c) = setup(&options).await;
        db.fixture(include_str!("../../../../dev/hours.sql")).await;
        let t = ready(&p, 1).await;
        for _ in 3..60 {
            ok(get_session(&p, &t)).await;
        }
        if general == HIGH {
            assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted")
        } else {
            exec(&mut c, "begin").await;
            exec(&mut c, "lock ordering_session in access exclusive mode").await;
            limited(send(&p, &t), &mut c).await;
            exec(&mut c, "commit").await;
        }
    }
}
