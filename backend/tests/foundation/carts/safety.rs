use super::*;

#[tokio::test]
async fn credentials_validation_and_preflights() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let (t, s) = start(&p, ALL, "").await;
    let (other, _) = start(&p, "night-owl", "").await;
    let before = all_rows(&mut c).await;
    let raw = || request(Method::POST, url(&p, ALL) + "/confirmation", &t);
    check(raw().header("origin", ORIGIN), 403, true).await;
    check(
        raw().header("origin", OTHER).header("x-ls-request", "1"),
        403,
        false,
    )
    .await;
    check(confirm_at(&p, "nonexistent", &t, 1, 1), 404, true).await;
    let link = s["private_link"]
        .as_str()
        .unwrap()
        .split_once('#')
        .unwrap()
        .1;
    check(send(&p, "").header("x-ls-link", link), 401, true).await;
    check(send(&p, &other), 401, true).await;
    let bad = "__Host-ls-o-all-hours=bad";
    for cookie in [bad, &other.replace("night-owl", ALL)] {
        let r = send(&p, cookie).send().await.unwrap();
        assert_eq!(r.status(), 401);
        assert_eq!(
            r.headers()["www-authenticate"],
            r#"LS-Session realm="ordering""#
        );
        assert!(
            r.headers()["set-cookie"]
                .to_str()
                .unwrap()
                .contains("Max-Age=0")
        );
    }
    for (body, field, problem) in [
        ("{", "body", "unreadable"),
        ("[]", "body", "unreadable"),
        (r#"{"x":1,"details_version":false}"#, "revision", "missing"),
        (
            r#"{"details_version":-1,"revision":0}"#,
            "revision",
            "invalid",
        ),
        (r#"{"revision":1,"x":0}"#, "details_version", "missing"),
        (
            r#"{"x":1,"revision":1,"details_version":-1}"#,
            "details_version",
            "invalid",
        ),
        (
            r#"{"x":1,"revision":1,"details_version":1}"#,
            "body",
            "unknown_field",
        ),
    ] {
        invalid(
            trusted(raw())
                .header("content-type", "application/json")
                .body(body),
            field,
            problem,
        )
        .await;
    }
    invalid(trusted(raw()).body("{}"), "body", "unreadable").await;
    invalid(
        trusted(request(Method::POST, url(&p, ALL) + "/confirmation", "")).body(vec![0; 16385]),
        "body",
        "too_large",
    )
    .await;
    for method in ["POST", "GET", "PUT"] {
        for list in [
            None,
            Some("Content-Type"),
            Some("X-LS-Request"),
            Some("X-LS-Request, CONTENT-TYPE"),
            Some("content-type,x-ls-request"),
            Some("content-type,x-ls-request,extra"),
        ] {
            let mut req = request(Method::OPTIONS, url(&p, ALL) + "/confirmation", "")
                .header("origin", ORIGIN)
                .header("access-control-request-method", method);
            if let Some(v) = list {
                req = req.header("access-control-request-headers", v)
            }
            let success = method == "POST" && !list.is_some_and(|x| x.contains("extra"));
            let (h, _) = check(req, if success { 204 } else { 404 }, true).await;
            if success {
                assert_eq!(h["access-control-allow-methods"], "POST");
                assert_eq!(h["access-control-max-age"], "600");
                assert_eq!(
                    h.get("access-control-allow-headers")
                        .map(|v| v.to_str().unwrap()),
                    list.map(|_| "content-type, x-ls-request")
                );
            } else {
                assert!(!h.contains_key("access-control-allow-methods"))
            }
        }
    }
    assert!(before == all_rows(&mut c).await);
    exec(&mut c,"update ordering_session set last_used_at=now()-interval '10 days',created_at=now()-interval '10 days'").await;
    let before = all_rows(&mut c).await;
    let r = send(&p, &t).send().await.unwrap();
    assert_eq!(r.status(), 401);
    assert!(
        r.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert!(before == all_rows(&mut c).await);
    logs(p, 0)
}

#[tokio::test]
async fn quote_and_restaurant_scope() {
    let (db, p, mut c) = lab(HIGH, HIGH).await;
    hours(&mut c, OPEN).await;
    let first = ready(&p, 1).await;
    let second = ready(&p, 2).await;
    ok(put(&p, CART, &second).json(&one(1, 112))).await;
    let before = stored(&mut c).await;
    exec(&mut c, "begin").await;
    exec(&mut c, "select id from quote where revision=2 for update").await;
    let answer = ok(confirm_at(&p, ALL, &first, 2, 1)).await;
    assert_eq!(answer["changed"], json!(["revision"]));
    assert_eq!(answer["quote"]["revision"], 1);
    assert!(before == stored(&mut c).await);
    exec(&mut c, "commit").await;
    let owl = prepared(
        &p,
        "night-owl",
        cart(0, vec![line(201, 1, &[202]), line(203, 1, &[])]),
        1,
        "no",
    )
    .await;
    for (code, t, total) in [(ALL, &first, 1093), ("night-owl", &owl, 1892)] {
        let r = ok(confirm_at(&p, code, t, 1, 1)).await;
        assert_eq!(r["order"]["number"], "001");
        assert_eq!(r["order"]["total_cents"], total);
        assert_eq!(
            ok(request(Method::GET, url(&p, code), t).header("origin", ORIGIN)).await["last_outcome"]
                ["order"],
            r["order"]
        );
    }
    let mut app = db.app().await;
    for n in 0..=2 {
        if n > 0 {
            sqlx::query("select set_config('app.restaurant_id',$1,false)")
                .bind(format!("01900000-0000-7000-8000-{n:012}"))
                .execute(&mut app)
                .await
                .unwrap();
        }
        for table in [
            "customer_order",
            "order_event",
            "order_line",
            "location_ordering_state",
        ] {
            let sql = format!(
                "select count(*),count(*) filter(where restaurant_id<>current_restaurant()) from {table}"
            );
            let actual: (i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
                .fetch_one(&mut app)
                .await
                .unwrap();
            assert_eq!(
                actual,
                (
                    if n == 0 {
                        0
                    } else if table == "order_line" {
                        n
                    } else {
                        1
                    },
                    0
                )
            );
        }
    }
}

#[tokio::test]
async fn constraints_and_privileges() {
    let (db, p, mut c) = lab(HIGH, HIGH).await;
    let t = ready(&p, 1).await;
    ok(put(&p, CART, &t).json(&one(1, 107))).await;
    ok(confirm_at(&p, ALL, &t, 2, 1)).await;
    let t = ready(&p, 2).await;
    ok(send(&p, &t)).await;
    let mut app = db.app().await;
    exec(
        &mut app,
        "set app.restaurant_id='01900000-0000-7000-8000-000000000001'",
    )
    .await;
    for q in [
        "update customer_order set total_cents=0",
        "update customer_order set status='ready'",
        "update order_line set quantity=1",
        "update order_event set action='accepted'",
        "delete from order_event",
        "delete from customer_order",
        "delete from order_line",
        "delete from location_ordering_state",
        "delete from quote",
    ] {
        denied(&mut app, q, "42501").await
    }
    for q in [
        "update customer_order set quote_id=(select quote_id from customer_order limit 1)",
        "update customer_order set business_date=current_date,order_number=1",
        "update quote set status='accepted',outcome='accepted',decided_at=now(),decided_contact_number='+14155550000' where status='superseded'",
        "insert into order_event select uuidv7(),restaurant_id,location_id,order_id,action,from_status,to_status,allergy_answer,order_version,ordering_session_id,occurred_at from order_event",
    ] {
        denied(&mut c, q, "23505").await;
    }
    for q in [
        "update quote set outcome_reason='allergy' where status='accepted'",
        "update quote set status='not_accepted',outcome='needs_staff' where status='accepted'",
        "update quote set status='not_accepted',outcome='not_accepted',outcome_reason='allergy' where status='accepted'",
        "update quote set status='current' where status='accepted'",
        "update customer_order set total_cents=total_cents+1",
    ] {
        denied(&mut c, q, "23514").await
    }
    denied(&mut c, "delete from location_ordering_state", "23503").await;
}

#[tokio::test]
async fn history_never_bootstraps_state() {
    for accepted in [false, true] {
        let (db, p, mut c) = lab(HIGH, HIGH).await;
        let t = prepared(&p, ALL, one(0, 105), 1, if accepted { "no" } else { "yes" }).await;
        assert_eq!(
            ok(send(&p, &t)).await["outcome"],
            if accepted { "accepted" } else { "needs_staff" }
        );
        if accepted {
            db.fixture("update customer_order set business_date=business_date-1;update location_ordering_state set order_counter_date=order_counter_date-1;
 alter table customer_order drop constraint customer_order_restaurant_id_location_id_fkey;").await;
        }
        exec(
            &mut c,
            "create table saved as select * from location_ordering_state",
        )
        .await;
        exec(&mut c, "delete from location_ordering_state").await;
        let next = ready(&p, 2).await;
        let b = all_rows(&mut c).await;
        check(send(&p, &next), 500, true).await;
        if accepted {
            check(
                put(&p, DETAILS, &t).json(&json!({"details_version":1,"allergy_answer":"yes"})),
                500,
                true,
            )
            .await;
        }
        assert!(b == all_rows(&mut c).await);
        exec(
            &mut c,
            "insert into location_ordering_state select * from saved",
        )
        .await;
        if accepted {
            exec(&mut c,"alter table customer_order add foreign key(restaurant_id,location_id) references location_ordering_state(restaurant_id,location_id)").await;
        }
        assert_eq!(ok(send(&p, &next)).await["order"]["number"], "001");
        logs(p, if accepted { 2 } else { 1 });
    }
}

#[tokio::test]
async fn successful_commit_uses_the_only_address_allowance() {
    let (_db, p, mut c) = lab("1", HIGH).await;
    exec(&mut c, STATE).await;
    let first = ready(&p, 1).await;
    assert_eq!(ok(send(&p, &first)).await["order"]["number"], "001");
    let second = ready(&p, 2).await;
    races::limited(send(&p, &second), &mut c).await;
    assert_eq!(changes(&mut c).await, 1);
    logs(p, 0);
}

#[tokio::test]
async fn rollback_restores_everything() {
    for kind in ["statement", "commit", "control"] {
        let (db, p, mut c) = lab(if kind == "control" { HIGH } else { "1" }, HIGH).await;
        let t = ready(&p, 1).await;
        exec(&mut c, STATE).await;
        if kind != "control" {
            db.fixture("create function fail() returns trigger language plpgsql as $$begin raise exception 'test';end$$").await;
            exec(&mut c,if kind=="commit"{"create constraint trigger refuse after insert on order_event deferrable initially deferred for each row execute function fail()"}else{"create trigger refuse before insert on order_event for each row execute function fail()"}).await;
            let snapshot = "select jsonb_build_array((select to_jsonb(q)-'first_confirmed_at'-'confirmed_details_version'-'confirmed_contact_number' from quote q),(select jsonb_agg(l order by id) from quote_line l))::text";
            let original = scalar::<String>(&mut c, snapshot).await;
            let orders = frozen(&mut c).await;
            let last = used(&mut c).await;
            check(send(&p, &t), 500, true).await;
            no_order(&mut c).await;
            assert!(orders == frozen(&mut c).await);
            assert!(original == scalar::<String>(&mut c, snapshot).await);
            assert!(scalar::<bool>(&mut c,"select status='current' and outcome is null and first_confirmed_at is not null and confirmed_details_version=1 and confirmed_contact_number is not null from quote").await);
            assert!(scalar::<bool>(&mut c,"select count(*)=1 and bool_and(status='pending' and kind='complete_confirmation' and subject_id=(select id from quote)) from job").await);
            assert!(used(&mut c).await > last);
            exec(&mut c, "drop trigger refuse on order_event").await;
        }
        assert_eq!(ok(send(&p, &t)).await["order"]["number"], "001");
        let second = ready(&p, 2).await;
        if kind == "control" {
            ok(send(&p, &second)).await;
        } else {
            races::limited(send(&p, &second), &mut c).await;
        }
        logs(p, usize::from(kind != "control"));
    }
}
