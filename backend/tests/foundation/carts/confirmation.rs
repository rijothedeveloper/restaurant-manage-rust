use super::*;
const ADDRESS: &str = "CONFIRMATION_ADDRESS_LIMIT";
const NUMBER: &str = "CONFIRMATION_NUMBER_LIMIT";
const GENERAL: &str = "SESSION_RATE_LIMIT_REQUESTS";
const HIGH: &str = "10000";
const OPEN:&str="INSERT INTO service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute)
 SELECT restaurant_id,id,i,0,1440,0,1440 FROM location CROSS JOIN generate_series(1,7) i ON CONFLICT DO NOTHING";
const STATE: &str = "INSERT INTO location_ordering_state(restaurant_id,location_id) SELECT restaurant_id,id FROM location WHERE public_code='all-hours'";
const NAME: &str = "TestMarkerEight";
async fn lab(address: &str, number: &str) -> (CopyDb, Process, PgConnection) {
    let lab = setup(&[(GENERAL, HIGH), (ADDRESS, address), (NUMBER, number)]).await;
    lab.0
        .fixture(include_str!("../../../../dev/hours.sql"))
        .await;
    lab
}
fn confirm_at(p: &Process, code: &str, t: &str, r: i32, v: i32) -> RequestBuilder {
    trusted(request(Method::POST, url(p, code) + "/confirmation", t))
        .json(&json!({"revision":r,"details_version":v}))
}
fn send(p: &Process, t: &str) -> RequestBuilder {
    confirm_at(p, ALL, t, 1, 1)
}
fn info(n: i32, answer: &str) -> Value {
    json!({"pickup_name":NAME,"contact_number":format!("415555{n:04}"),"allergy_answer":answer,"details_version":0})
}
async fn prepared(p: &Process, code: &str, input: Value, n: i32, answer: &str) -> String {
    let (t, _) = start(p, code, "").await;
    assert_eq!(
        ok(put_at(p, code, CART, &t).json(&input)).await["outcome"],
        "priced"
    );
    assert_eq!(
        ok(put_at(p, code, DETAILS, &t).json(&info(n, answer))).await["outcome"],
        "saved"
    );
    t
}
async fn ready(p: &Process, n: i32) -> String {
    prepared(p, ALL, one(0, 105), n, "no").await
}
async fn changes(c: &mut PgConnection) -> i64 {
    scalar(
        c,
        "select coalesce(sum(change_counter),0)::bigint from location_ordering_state",
    )
    .await
}
async fn frozen(c: &mut PgConnection) -> String {
    scalar(c,"select json_build_array((select json_agg(o order by id) from customer_order o),(select json_agg(l order by id) from order_line l),(select json_agg(e order by id) from order_event e),(select json_agg(s order by location_id) from location_ordering_state s))::text").await
}
async fn all_rows(c: &mut PgConnection) -> String {
    format!(
        "{}{}{}",
        stored(c).await,
        frozen(c).await,
        scalar::<String>(
            c,
            "select coalesce(json_agg(s order by id)::text,'') from ordering_session s"
        )
        .await
    )
}
async fn no_order(c: &mut PgConnection) {
    assert!(scalar::<bool>(c,"select not exists(select from customer_order) and not exists(select from order_line) and not exists(select from order_event) and not exists(select from location_ordering_state where order_counter<>0)").await);
}
fn logs(p: Process, count: usize) {
    let events = p.finish();
    assert_eq!(
        events
            .iter()
            .filter(|e| e["event"] == "request_failed")
            .count(),
        count
    );
    let text = json!(events).to_string();
    for m in [
        NAME,
        "415555",
        "uncertain",
        "allergy_answer",
        "pickup_name",
        "contact_number",
        "details_version",
        "\"yes\"",
        "\"no\"",
    ] {
        assert!(!text.contains(m))
    }
}

#[tokio::test]
async fn acceptance_snapshot_and_replay() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let t = prepared(
        &p,
        ALL,
        cart(0, vec![line(101, 2, &[102]), line(112, 1, &[])]),
        100,
        "no",
    )
    .await;
    let expected = json!({"outcome":"accepted","order":{"number":"001","total_cents":1351,"total_text":"$13.51","pickup_estimate_minutes":15,"payment":"pay_at_pickup"}});
    let before = used(&mut c).await;
    assert_eq!(ok(send(&p, &t)).await, expected);
    assert!(used(&mut c).await > before);
    assert_eq!(changes(&mut c).await, 1);
    assert!(scalar::<bool>(&mut c,"select o.order_number=1 and o.status='accepted' and o.version=1 and o.subtotal_cents=1248 and o.taxable_subtotal_cents=1098 and o.tax_cents=103 and o.total_cents=1351 and o.tax_rate_thousandths=9375 and o.tax_method='subtotal_half_up'
 and o.pickup_name=s.pickup_name and o.contact_number=s.contact_number and q.decided_contact_number=s.contact_number and o.pickup_at=o.accepted_at+interval '15 minutes'
 and o.accepted_at=e.occurred_at and q.decided_at=o.accepted_at and q.status='accepted' and q.outcome='accepted'
 and e.action='accepted' and e.from_status is null and e.to_status='accepted' and e.order_version=1 and e.ordering_session_id=s.id
 from customer_order o join quote q on q.id=o.quote_id join ordering_session s on s.id=q.ordering_session_id join order_event e on e.order_id=o.id").await);
    assert!(scalar::<bool>(&mut c,"select count(*)=2 and bool_and(to_jsonb(l)-'id'-'order_id'=to_jsonb(q)-'id'-'quote_id') from order_line l join quote_line q using(position)").await);
    let original = frozen(&mut c).await;
    let quotes = stored(&mut c).await;
    exec(
        &mut c,
        "update menu_item set base_price_cents=12,name='Changed'",
    )
    .await;
    exec(&mut c, "update location set tax_rate_thousandths=1").await;
    for (r, v) in [(1, 1), (9, 0)] {
        assert_eq!(ok(confirm_at(&p, ALL, &t, r, v)).await, expected)
    }
    let s = ok(get_session(&p, &t)).await;
    assert_eq!(
        s["last_outcome"],
        json!({"outcome":"accepted","revision":1,"reason":null,"order":expected["order"]})
    );
    assert_eq!(s["notices"], json!([]));
    let before = all_rows(&mut c).await;
    for id in [107, 999] {
        let locked = ok(put(&p, CART, &t).json(&one(0, id))).await;
        assert_eq!(
            locked,
            json!({"outcome":"locked","reason":"order_accepted","quote":s["quote"],"problems":[]})
        );
    }
    for input in [
        json!({"details_version":1,"allergy_answer":"no"}),
        json!({"details_version":2,"pickup_name":"Changed"}),
    ] {
        assert!(
            ok(put(&p, DETAILS, &t).json(&input)).await
                == json!({"outcome":"locked","reason":"order_accepted","details":s["details"],"allergy_alert":false})
        );
    }
    invalid(
        put(&p, CART, &t).json(&json!({})),
        "based_on_revision",
        "missing",
    )
    .await;
    assert!(before == all_rows(&mut c).await);
    assert!(original == frozen(&mut c).await && quotes == stored(&mut c).await);
    logs(p, 0)
}

#[tokio::test]
async fn missing_stale_and_review() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let (t, _) = start(&p, ALL, "").await;
    let before = used(&mut c).await;
    assert_eq!(
        ok(send(&p, &t)).await,
        json!({"outcome":"incomplete","missing":["cart"]})
    );
    assert!(used(&mut c).await > before);
    let s = ok(get_session(&p, &t)).await;
    assert!(s["last_outcome"].is_null() && s["notices"] == json!([]));
    ok(put(&p, CART, &t).json(&cart(0, vec![]))).await;
    assert_eq!(
        ok(confirm_at(&p, ALL, &t, 1, 0)).await["missing"],
        json!(["cart", "allergy_answer", "pickup_name", "contact_number"])
    );
    ok(put(&p, DETAILS, &t).json(&json!({"details_version":0,"contact_number":PHONE}))).await;
    assert_eq!(
        ok(send(&p, &t)).await["missing"],
        json!(["cart", "allergy_answer", "pickup_name"])
    );
    assert_eq!(
        scalar::<i64>(&mut c, "select count(*) from location_ordering_state").await,
        0
    );
    ok(put(&p, CART, &t).json(&one(1, 105))).await;
    ok(put(&p, DETAILS, &t)
        .json(&json!({"details_version":1,"pickup_name":NAME,"allergy_answer":"yes"})))
    .await;
    let stored_before = stored(&mut c).await;
    let s = ok(get_session(&p, &t)).await;
    for (r, v, list) in [
        (1, 2, json!(["revision"])),
        (2, 1, json!(["details"])),
        (1, 1, json!(["revision", "details"])),
    ] {
        let before = used(&mut c).await;
        let res = ok(confirm_at(&p, ALL, &t, r, v)).await;
        assert!(
            res == json!({"outcome":"reconfirm","changed":list,"quote":s["quote"],"details":s["details"],"problems":[]})
        );
        assert!(used(&mut c).await > before && stored_before == stored(&mut c).await);
    }
    assert_eq!(changes(&mut c).await, 0);
    no_order(&mut c).await;
    let (t, _) = start(&p, ALL, "").await;
    ok(put(&p, CART, &t).json(&one(0, 105))).await;
    assert_eq!(
        ok(confirm_at(&p, ALL, &t, 1, 0)).await["outcome"],
        "incomplete"
    );
    ok(put(&p, DETAILS, &t).json(&info(1, "no"))).await;
    assert_eq!(ok(send(&p, &t)).await["order"]["number"], "001");
}

#[tokio::test]
async fn refused_review_and_late_disclosure() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let t = prepared(&p, ALL, one(0, 105), 1, "yes").await;
    let refused = json!({"outcome":"needs_staff","reason":"allergy"});
    assert_eq!(ok(send(&p, &t)).await, refused);
    let s = ok(get_session(&p, &t)).await;
    assert_eq!(
        s["last_outcome"],
        json!({"outcome":"needs_staff","reason":"allergy","order":null,"revision":1})
    );
    assert_eq!(
        s["notices"],
        json!([{"kind":"call_restaurant","text":"No order was placed. Please call the restaurant to place this order."}])
    );
    assert_eq!(
        ok(put(&p, DETAILS, &t).json(&json!({"details_version":1,"allergy_answer":"no"}))).await["outcome"],
        "saved"
    );
    assert_eq!(ok(confirm_at(&p, ALL, &t, 1, 2)).await, refused);
    let old = stored(&mut c).await;
    let stale = ok(put(&p, CART, &t).json(&one(0, 105))).await;
    assert_eq!(stale["outcome"], "stale");
    assert_eq!(stale["quote"], s["quote"]);
    assert!(old == stored(&mut c).await);
    no_order(&mut c).await;
    assert_eq!(
        ok(put(&p, CART, &t).json(&one(1, 105))).await["quote"]["revision"],
        2
    );
    let s = ok(get_session(&p, &t)).await;
    assert!(s["last_outcome"].is_null() && s["notices"] == json!([]));
    assert_eq!(ok(send(&p, &t)).await, refused);
    assert_eq!(changes(&mut c).await, 1);
    assert_eq!(
        ok(confirm_at(&p, ALL, &t, 2, 2)).await["order"]["number"],
        "001"
    );
    assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
    assert_eq!(
        ok(put(&p, CART, &t).json(&one(1, 107))).await["outcome"],
        "locked"
    );
    assert_eq!(changes(&mut c).await, 2);
    let old = stored(&mut c).await;
    for answer in ["uncertain", "yes"] {
        let r =
            ok(put(&p, DETAILS, &t).json(&json!({"details_version":0,"allergy_answer":answer})))
                .await;
        assert_eq!(r["outcome"], "locked");
        assert_eq!(r["details"]["allergy_answer"], "no");
        assert_eq!(r["allergy_alert"], true);
        assert_eq!(changes(&mut c).await, 3);
        assert!(old == stored(&mut c).await);
    }
    assert!(scalar::<bool>(&mut c,"select count(*)=1 and bool_and(e.order_version=2 and o.version=2 and e.from_status=e.to_status and e.to_status=o.status and o.status='accepted' and e.allergy_answer='uncertain' and o.total_cents=1093 and e.ordering_session_id=q.ordering_session_id) from order_event e join customer_order o on e.order_id=o.id join quote q on o.quote_id=q.id where action='allergy_disclosed'").await);
    denied(&mut c,"insert into order_event select uuidv7(),restaurant_id,location_id,order_id,action,from_status,to_status,allergy_answer,3,ordering_session_id,occurred_at from order_event where action='allergy_disclosed'","23505").await;
    assert_eq!(
        ok(get_session(&p, &t)).await["notices"],
        json!([{"kind":"allergy_alert","text":"Your order was already placed and has not been changed. The restaurant has been shown your allergy answer. It has not confirmed that it can accommodate it. Please call the restaurant before you collect."}])
    );
    logs(p, 0)
}

const OUTSIDE:&str="insert into service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute)
 select restaurant_id,id,extract(isodow from (clock_timestamp() at time zone time_zone)::date+3),0,1440,0,1440 from location where public_code='all-hours'";
const PICKUP:&str="insert into service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute)
 select restaurant_id,id,extract(isodow from (clock_timestamp() at time zone time_zone)::date+i),0,1440,0,1440 from location cross join generate_series(0,1) i where public_code='all-hours'";
async fn hours(c: &mut PgConnection, kind: &'static str) {
    exec(c, "delete from service_period").await;
    exec(c, kind).await;
    if kind == PICKUP {
        exec(
            c,
            "update location set preparation_minutes=2940 where public_code='all-hours'",
        )
        .await;
    }
}
#[tokio::test]
async fn staff_item_below_default_limit_still_needs_staff() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let t = prepared(&p, ALL, one(0, 111), 1, "no").await;
    assert!(
        scalar::<bool>(
            &mut c,
            "select q.subtotal_cents=249 and l.automatic_acceptance_limit_cents=5000
        from quote q join location l on l.id=q.location_id"
        )
        .await
    );
    assert_eq!(
        ok(send(&p, &t)).await,
        json!({"outcome":"needs_staff","reason":"item_needs_staff"})
    );
    assert_eq!(changes(&mut c).await, 1);
    no_order(&mut c).await;
}

#[tokio::test]
async fn unanswered_allergy_precedes_no_hours() {
    let (_db, p, mut c) = lab(HIGH, HIGH).await;
    let code = "closed-cafe";
    let (t, _) = start(&p, code, "").await;
    let input = cart(0, vec![line(301, 1, &[301, 304, 314])]);
    assert_eq!(
        ok(put_at(&p, code, CART, &t).json(&input)).await["outcome"],
        "priced"
    );
    let save = |body: Value| put_at(&p, code, DETAILS, &t).json(&body);
    let details = json!({"details_version":0,"pickup_name":NAME,"contact_number":PHONE});
    assert_eq!(ok(save(details)).await["outcome"], "saved");
    let before = stored(&mut c).await;
    assert_eq!(
        ok(confirm_at(&p, code, &t, 1, 1)).await,
        json!({"outcome":"incomplete","missing":["allergy_answer"]})
    );
    assert!(before == stored(&mut c).await);
    assert_eq!(changes(&mut c).await, 0);
    no_order(&mut c).await;

    let answer = json!({"details_version":1,"allergy_answer":"no"});
    assert_eq!(ok(save(answer)).await["outcome"], "saved");
    assert_eq!(
        ok(confirm_at(&p, code, &t, 1, 2)).await,
        json!({"outcome":"not_accepted","reason":"no_hours"})
    );
    assert_eq!(changes(&mut c).await, 1);
    no_order(&mut c).await;
}

#[tokio::test]
async fn final_reasons_survive_removed_causes() {
    for reason in [
        "allergy",
        "no_hours",
        "outside_hours",
        "closed_at_pickup",
        "item_needs_staff",
        "large_order",
    ] {
        let (_db, p, mut c) = lab(HIGH, HIGH).await;
        let mut code = ALL;
        let mut input = one(0, 105);
        let mut allergy = "no";
        match reason {
            "allergy" => {
                exec(&mut c, "delete from service_period").await;
                allergy = "uncertain"
            }
            "no_hours" => {
                code = "closed-cafe";
                input = cart(0, vec![line(301, 1, &[301, 304, 314])])
            }
            "outside_hours" => hours(&mut c, OUTSIDE).await,
            "closed_at_pickup" => hours(&mut c, PICKUP).await,
            "item_needs_staff" => {
                input = one(0, 111);
                exec(
                    &mut c,
                    "update location set automatic_acceptance_limit_cents=100",
                )
                .await
            }
            _ => {
                exec(
                    &mut c,
                    "update location set automatic_acceptance_limit_cents=998",
                )
                .await
            }
        }
        let t = prepared(&p, code, input, 2, allergy).await;
        if reason == "outside_hours" {
            exec(&mut c, "update menu_item set base_price_cents=200").await
        }
        let call = |v| confirm_at(&p, code, &t, 1, v);
        let kind = if matches!(reason, "allergy" | "item_needs_staff" | "large_order") {
            "needs_staff"
        } else {
            "not_accepted"
        };
        let expected = json!({"outcome":kind,"reason":reason});
        let u = used(&mut c).await;
        assert_eq!(ok(call(1)).await, expected);
        assert!(used(&mut c).await > u);
        let before = stored(&mut c).await;
        assert_eq!(changes(&mut c).await, 1);
        let read = ok(request(Method::GET, url(&p, code), &t).header("origin", ORIGIN)).await;
        assert_eq!(
            read["last_outcome"],
            json!({"outcome":kind,"reason":reason,"revision":1,"order":null})
        );
        assert_eq!(
            read["notices"].as_array().unwrap().len(),
            usize::from(kind == "needs_staff")
        );
        exec(&mut c, OPEN).await;
        exec(
            &mut c,
            "update location set automatic_acceptance_limit_cents=10000",
        )
        .await;
        exec(&mut c, "update menu_item set is_staff_needed=false").await;
        ok(put_at(&p, code, DETAILS, &t)
            .json(&json!({"details_version":1,"pickup_name":"Another","allergy_answer":"no"})))
        .await;
        for v in [1, 2] {
            assert_eq!(ok(call(v)).await, expected)
        }
        assert!(before == stored(&mut c).await);
        assert_eq!(changes(&mut c).await, 1);
        no_order(&mut c).await;
    }
}
#[tokio::test]
async fn reprice_changes_only_and_priority() {
    for (stmt, words) in [
        (
            "update menu_item set base_price_cents=1099",
            json!(["price"]),
        ),
        ("update menu_item set name='Different'", json!(["contents"])),
        (
            "update menu_item set sold_out_state='until_restored'",
            json!(["contents"]),
        ),
        (
            "update location set tax_rate_thousandths=10000",
            json!(["price"]),
        ),
        (
            "update location set preparation_minutes=25",
            json!(["preparation_time"]),
        ),
        (
            "update menu_item set is_taxable=false",
            json!(["price", "contents"]),
        ),
        (
            "update menu_item set base_price_cents=1099;update location set preparation_minutes=25",
            json!(["price", "preparation_time"]),
        ),
        (
            "update menu_item set base_price_cents=1099 where name='Dal Tadka'",
            json!(["price"]),
        ),
    ] {
        let (db, p, mut c) = lab(HIGH, HIGH).await;
        if stmt.contains("where") {
            hours(&mut c, PICKUP).await
        }
        let t = prepared(&p, ALL, one(0, 107), 3, "no").await;
        db.fixture(stmt).await;
        let v = ok(send(&p, &t)).await;
        assert_eq!(v["outcome"], "reconfirm");
        assert_eq!(v["changed"], words);
        assert_eq!(v["quote"]["revision"], 2);
        if stmt.contains("1099") {
            assert_eq!(v["quote"]["total_cents"], 1202)
        }
        if stmt.contains("minutes") {
            assert_eq!(v["quote"]["pickup_estimate_minutes"], 25)
        }
        if stmt.contains("Different") {
            assert_eq!(v["quote"]["lines"][0]["name"], "Different")
        }
        if stmt.contains("tax_rate") {
            assert_eq!(v["quote"]["total_cents"], 1099)
        }
        if stmt.contains("taxable") {
            assert_eq!(v["quote"]["total_cents"], 999)
        }
        if stmt.contains("sold_out") {
            assert_eq!(v["problems"][0]["kind"], "sold_out");
            assert_eq!(
                ok(confirm_at(&p, ALL, &t, 2, 1)).await["missing"],
                json!(["cart_problem"])
            );
        }
        assert_eq!(ok(get_session(&p, &t)).await["quote"], v["quote"]);
        assert!(scalar::<bool>(&mut c,"select array_agg(status order by revision)=array['superseded','current'] from quote").await);
        assert_eq!(changes(&mut c).await, 0);
        no_order(&mut c).await;
    }
}
#[tokio::test]
async fn subtotal_boundary_and_statuses() {
    for (limit, status) in [(999, "acknowledged"), (1000, "ready"), (999, "collected")] {
        let (_db, p, mut c) = lab(HIGH, HIGH).await;
        let t = ready(&p, 1).await;
        sqlx::query("update location set automatic_acceptance_limit_cents=$1")
            .bind(i64::from(limit))
            .execute(&mut c)
            .await
            .unwrap();
        assert_eq!(ok(send(&p, &t)).await["order"]["total_cents"], 1093);
        sqlx::query("update customer_order set status=$1")
            .bind(status)
            .execute(&mut c)
            .await
            .unwrap();
        let alert = status != "collected";
        for value in ["yes", "yes", "uncertain"] {
            let answer =
                ok(put(&p, DETAILS, &t).json(&json!({"details_version":1,"allergy_answer":value})))
                    .await;
            assert_eq!(answer["outcome"], "locked");
            assert_eq!(answer["allergy_alert"], alert);
        }
        assert_eq!(changes(&mut c).await, 1 + i64::from(alert));
        assert_eq!(
            scalar::<i32>(&mut c, "select version from customer_order").await,
            1 + i32::from(alert)
        );
        assert_eq!(scalar::<i64>(&mut c,"select count(*) from order_event e join customer_order o on o.id=e.order_id where action='allergy_disclosed' and e.from_status=o.status and e.to_status=o.status and e.allergy_answer='yes'").await,i64::from(alert));
    }
}
#[path = "races.rs"]
mod races;
#[path = "safety.rs"]
mod safety;
