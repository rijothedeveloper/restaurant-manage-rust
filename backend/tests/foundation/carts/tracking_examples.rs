use super::*;
use chrono::{DateTime, SecondsFormat, Utc};

const FIXED: &str = "2027-01-01T12:00:00Z";
fn instant(value: &Value) -> DateTime<Utc> {
    let text = value.as_str().unwrap();
    let at = text.parse::<DateTime<Utc>>().unwrap();
    assert_eq!(at.to_rfc3339_opts(SecondsFormat::Secs, true), text);
    at
}
async fn pair(out: &mut Value, label: &str, p: &Process, t: &str, c: &mut PgConnection) {
    let before = snapshot(c, true).await;
    let read = ok(get_session(p, t)).await;
    assert!(before == snapshot(c, true).await);
    let resumed = ok(resume(p, t)).await;
    assert!(read["private_link"] == resumed["private_link"]);
    for (route, mut v) in [("C3", resumed), ("C7", read)] {
        assert!(
            v["private_link"]
                .as_str()
                .unwrap()
                .starts_with("/o/all-hours/order#")
                && link(&v).len() == 80
        );
        v["private_link"] = json!(format!(
            "/o/all-hours/order#01900000-0000-7000-8000-000000000001.{}",
            "A".repeat(43)
        ));
        instant(&v["session"]["expires_at"]);
        v["session"]["expires_at"] = json!("2027-01-01T13:00:00Z");
        if label == "pending" {
            assert_eq!(v["last_outcome"], Value::Null);
            let pending = &mut v["pending_confirmation"];
            assert_eq!(pending["revision"], 1);
            let stored: DateTime<Utc> = scalar(c, "select first_confirmed_at from quote").await;
            assert_eq!(
                pending["first_confirmed_at"],
                stored.to_rfc3339_opts(SecondsFormat::Secs, true)
            );
            assert!(instant(&pending["as_of"]) >= instant(&pending["first_confirmed_at"]));
            pending["first_confirmed_at"] = json!(FIXED);
            pending["as_of"] = json!(FIXED);
        } else {
            assert_eq!(v.get("pending_confirmation"), Some(&Value::Null));
        }
        out[route][label] = v;
    }
    assert_eq!(out["C3"][label], out["C7"][label]);
}

fn private_fields_absent(body: &Value) {
    let text = body.to_string().to_lowercase();
    for token in [
        "trackingfixture",
        "allergy",
        "reason",
        "revision",
        "_id",
        "\"id\"",
        "\"yes\"",
        "\"no\"",
        "uncertain",
        "details",
        "contact",
        "pickup_name",
    ] {
        assert!(!text.contains(token));
    }
    for part in "4159952671".as_bytes().windows(4) {
        assert!(!text.contains(std::str::from_utf8(part).unwrap()));
    }
}

async fn accepted(out: &mut Value) {
    let (_db, p, mut c) = lab().await;
    let (t, v) = start(&p, ALL, "").await;
    let read = || answer(track(&p, link(&v)), 200);
    pair(out, "empty", &p, &t, &mut c).await;
    out["C8"]["empty"] = read().await;
    out["C8"]["not_found"] = answer(track(&p, "bad"), 404).await;
    out["C6"]["incomplete"] = ok(send(&p, &t)).await;
    let input = cart(0, vec![line(101, 2, &[102]), line(112, 1, &[])]);
    out["C4"]["priced"] = ok(put(&p, CART, &t).json(&input)).await;
    pair(out, "priced", &p, &t, &mut c).await;
    assert_eq!(read().await, out["C8"]["empty"]);
    out["C4"]["stale"] = ok(put(&p, CART, &t).json(&one(0, 105))).await;
    out["C5"]["saved"] = ok(put(&p, DETAILS, &t).json(&details("no"))).await;
    out["C5"]["stale"] = ok(put(&p, DETAILS, &t).json(&details("yes"))).await;
    out["C6"]["reconfirm"] = ok(
        trusted(request(Method::POST, url(&p, ALL) + "/confirmation", &t))
            .json(&json!({"revision":2,"details_version":1})),
    )
    .await;
    out["C6"]["accepted"] = ok(send(&p, &t)).await;
    pair(out, "accepted", &p, &t, &mut c).await;
    out["C4"]["locked"] = ok(put(&p, CART, &t).json(&one(1, 105))).await;
    out["C5"]["locked"] = ok(put(&p, DETAILS, &t).json(&details("no"))).await;
    let mut tracked = read().await;
    private_fields_absent(&tracked);
    for field in ["number", "total_cents", "total_text", "payment"] {
        assert_eq!(
            tracked["order"][field],
            out["C6"]["accepted"]["order"][field]
        );
    }
    out["C5"]["locked_alert"] = ok(put(&p, DETAILS, &t).json(&details("yes"))).await;
    pair(out, "accepted_alert", &p, &t, &mut c).await;
    assert_eq!(
        out["C7"]["accepted_alert"]["notices"][0]["kind"],
        "allergy_alert"
    );
    let after = read().await;
    private_fields_absent(&after);
    assert_eq!(after, tracked);
    assert_eq!(after["notices"], json!([]));
    let times: (DateTime<Utc>, DateTime<Utc>) =
        sqlx::query_as("select accepted_at,pickup_at from customer_order")
            .fetch_one(&mut c)
            .await
            .unwrap();
    for (k, time, fixed) in [
        ("accepted_at", times.0, FIXED),
        ("pickup_at", times.1, "2027-01-01T12:15:00Z"),
    ] {
        assert_eq!(
            tracked["order"][k],
            time.to_rfc3339_opts(SecondsFormat::Secs, true)
        );
        tracked["order"][k] = json!(fixed);
    }
    out["C8"]["accepted"] = tracked;
}

async fn refused(out: &mut Value) {
    let (_db, p, mut c) = lab().await;
    let (t, _) = start(&p, ALL, "").await;
    exec(
        &mut c,
        "update menu_item set sold_out_state='until_restored' where name='Dal Tadka'",
    )
    .await;
    ok(put(&p, CART, &t).json(&one(0, 107))).await;
    pair(out, "problem", &p, &t, &mut c).await;
    assert!(
        !out["C7"]["problem"]["problems"][0]["alternatives"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    for cause in ["allergy", "large_order", "no_hours"] {
        if cause == "large_order" {
            exec(
                &mut c,
                "update location set automatic_acceptance_limit_cents=100",
            )
            .await;
        }
        if cause == "no_hours" {
            exec(&mut c, "delete from service_period").await;
        }
        let (t, v) = start(&p, ALL, "").await;
        ok(put(&p, CART, &t).json(&one(0, 105))).await;
        ok(put(&p, DETAILS, &t).json(&details(if cause == "allergy" { "yes" } else { "no" })))
            .await;
        let decision = ok(send(&p, &t)).await;
        assert_eq!(decision["reason"], cause);
        let body = answer(track(&p, link(&v)), 200).await;
        private_fields_absent(&body);
        if cause == "large_order" {
            assert_eq!(body, out["C8"]["needs_staff"]);
            continue;
        }
        let label = decision["outcome"].as_str().unwrap();
        pair(out, label, &p, &t, &mut c).await;
        out["C8"][label] = body;
        out["C6"][label] = decision.clone();
    }
}

async fn pending(out: &mut Value) {
    let (db, p, mut c) = setup(&[("CONFIRMATION_RESPONSE_BUDGET_MS", "700")]).await;
    db.fixture(include_str!("../../../../dev/hours.sql")).await;
    let (t, v) = ready(&p).await;
    exec(&mut c, "begin").await;
    exec(&mut c, "lock table customer_order in share mode").await;
    out["C6"]["processing"] = ok(send(&p, &t)).await;
    assert_eq!(out["C6"]["processing"]["outcome"], "processing");
    exec(&mut c, "rollback").await;
    pair(out, "pending", &p, &t, &mut c).await;
    assert_eq!(answer(track(&p, link(&v)), 200).await, out["C8"]["empty"]);
    exec(
        &mut c,
        "update quote set first_confirmed_at=now()-interval '121 seconds'",
    )
    .await;
    let mut overdue = json!({});
    pair(&mut overdue, "pending", &p, &t, &mut c).await;
    assert_eq!(overdue["C7"]["pending"], out["C7"]["pending"]);
    out["C6"]["expired"] = ok(send(&p, &t)).await;
    pair(out, "expired", &p, &t, &mut c).await;
    out["C8"]["expired"] = answer(track(&p, link(&v)), 200).await;
    private_fields_absent(&out["C8"]["expired"]);
}

#[tokio::test]
async fn tracking_shared_ordering_examples() {
    let mut out = json!({});
    accepted(&mut out).await;
    refused(&mut out).await;
    pending(&mut out).await;
    let (_db, p, _c) = setup(&[("SESSION_RATE_LIMIT_REQUESTS", "4")]).await;
    let (t, _) = start(&p, ALL, "").await;
    for (status, req) in [
        (400, put(&p, CART, &t).json(&json!({}))),
        (401, get_session(&p, "")),
        (
            403,
            request(Method::POST, url(&p, ALL) + "s", "").header("origin", ORIGIN),
        ),
        (429, get_session(&p, &t)),
    ] {
        let mut err = check(req, status, true).await.1;
        uuid::Uuid::parse_str(err["error"]["request_id"].as_str().unwrap()).unwrap();
        err["error"]["request_id"] = json!("01900000-0000-7000-8000-000000000001");
        out["errors"][status.to_string()] = err;
    }
    let expected: Value =
        serde_json::from_str(include_str!("../../support/ordering-examples.json")).unwrap();
    assert!(out == expected, "ordering contract changed");
}
