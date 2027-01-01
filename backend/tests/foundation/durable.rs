//! Drive real C6 and scheduled calls. Every database, trigger and clock
//! adjustment belongs to this test's own clone.
use super::*;
use reqwest::RequestBuilder;
use sqlx::{Connection, PgConnection};
use uuid::Uuid;
type Db = PgConnection;
const ORIGIN: &str = "http://127.0.0.1:5173";
const ADDRESS: &str = "CONFIRMATION_ADDRESS_LIMIT";
const NUMBER: &str = "CONFIRMATION_NUMBER_LIMIT";
const GENERAL: &str = "SESSION_RATE_LIMIT_REQUESTS";
const BUDGET: &str = "CONFIRMATION_RESPONSE_BUDGET_MS";
const ALL: &str = "all-hours";
const NIGHT: &str = "night-owl";
const OLD: &str = "update quote set first_confirmed_at=now()-interval '121 seconds' where status='current' and first_confirmed_at is not null";
const DUE: &str = "update job set due_at=now()-interval '1 minute'";
const EXHAUSTED: &str = "update job set attempts=5,status='failed'";
const SESSION: &str = "select id from ordering_session for update";
const LOCATION: &str = "select location_id from location_ordering_state for update";
const ORDER: &str = "lock table customer_order in share mode";
const REJECT: &str = "create function refuse() returns trigger language plpgsql as $$begin raise exception 'fixture';end$$; create trigger refuse before insert on order_event for each row execute function refuse()";
const RESTORE: &str = "drop trigger refuse on order_event";
const COUNTS: &str = "select (select count(*) from customer_order),(select count(*) from job),(select coalesce(sum(change_counter),0)::bigint from location_ordering_state)";
fn program(db: &CopyDb, settings: &[(&str, &str)]) -> Process {
    let mut cmd = binary();
    cmd.env("CORS_ALLOWED_ORIGINS", ORIGIN)
        .env(BUDGET, "60000")
        .env(GENERAL, "10000")
        .env("TICK_SECRET", "a".repeat(64));
    Process::new(start_program(cmd, &db.url("DATABASE_URL"), settings))
}
async fn lab(settings: &[(&str, &str)]) -> (CopyDb, Process, Db) {
    let db = populated().await;
    db.fixture(include_str!("../../../dev/menu.sql")).await;
    db.fixture(include_str!("../../../dev/hours.sql")).await;
    let p = program(&db, settings);
    let c = Db::connect(&db.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap();
    (db, p, c)
}
fn api(p: &Process, code: &str, m: Method, path: &str, t: &str) -> RequestBuilder {
    let req = client()
        .request(m, format!("{}/api/v1/o/{code}/session{path}", p.base))
        .header("origin", ORIGIN)
        .header("x-ls-request", "1");
    if t.is_empty() {
        req
    } else {
        req.header("cookie", t)
    }
}
fn confirm(p: &Process, t: &str, rev: i32, v: i32) -> RequestBuilder {
    api(p, ALL, Method::POST, "/confirmation", t).json(&json!({"revision":rev,"details_version":v}))
}
fn send(p: &Process, t: &str) -> RequestBuilder {
    confirm(p, t, 1, 1)
}
async fn checked(req: RequestBuilder, status: u16) -> Value {
    let r = req.send().await.unwrap();
    assert_eq!(r.status(), status);
    assert_eq!(r.headers()["cache-control"], "no-store");
    assert_eq!(r.headers()["access-control-allow-origin"], ORIGIN);
    assert_eq!(r.headers()["access-control-allow-credentials"], "true");
    if status == 401 {
        assert!(!r.headers().contains_key("set-cookie"))
    }
    let v: Value = r.json().await.unwrap();
    if status == 503 {
        assert_eq!(v["error"]["code"], "unavailable")
    }
    v
}
async fn ok(req: RequestBuilder) -> Value {
    checked(req, 200).await
}
async fn get(p: &Process, t: &str) -> Value {
    ok(api(p, ALL, Method::GET, "", t)).await
}
async fn start(p: &Process, code: &str) -> String {
    let r = api(p, code, Method::POST, "s", "").send().await.unwrap();
    assert_eq!(r.status(), 201);
    r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}
fn cart(p: &Process, code: &str, t: &str, rev: i32, item: i32) -> RequestBuilder {
    api(p,code,Method::PUT,"/cart",t).json(&json!({"based_on_revision":rev,"lines":[{"item_id":format!("01900000-0000-7000-8003-{item:012}"),"quantity":1,"option_ids":[]}]}))
}
async fn ready_at(p: &Process, code: &str, answer: &str) -> String {
    let t = start(p, code).await;
    assert_eq!(
        ok(cart(p, code, &t, 0, if code == ALL { 105 } else { 203 })).await["outcome"],
        "priced"
    );
    let d=api(p,code,Method::PUT,"/details",&t).json(&json!({"details_version":0,"allergy_answer":answer,"pickup_name":"NineFixture","contact_number":"4155550123"}));
    assert_eq!(ok(d).await["outcome"], "saved");
    t
}
async fn ready(p: &Process) -> String {
    ready_at(p, ALL, "no").await
}
fn tick(p: &Process) -> RequestBuilder {
    client()
        .post(format!("{}/internal/tick", p.base))
        .header("x-ls-tick-secret", "a".repeat(64))
}
async fn run(p: &Process, code: u16) {
    assert_eq!(tick(p).send().await.unwrap().status(), code)
}
async fn exec(c: &mut Db, q: &'static str) {
    sqlx::raw_sql(q).execute(c).await.unwrap();
}
async fn yes(c: &mut Db, q: &'static str) {
    assert!(
        sqlx::query_scalar::<_, bool>(q).fetch_one(c).await.unwrap(),
        "{q}"
    )
}
async fn counts(c: &mut Db, n: i64, j: i64, k: i64) {
    assert_eq!(
        sqlx::query_as::<_, (i64, i64, i64)>(COUNTS)
            .fetch_one(c)
            .await
            .unwrap(),
        (n, j, k)
    )
}
async fn snapshot(c: &mut Db) -> String {
    state_snapshot(c, true, None).await
}

// Only C7 may update session use. A no-op job may update its own
// claim and completion fields, but no business data or other job.
async fn state_snapshot(c: &mut Db, allow_use: bool, running: Option<Uuid>) -> String {
    sqlx::query_scalar(r#"select jsonb_build_array(
        (select jsonb_agg(q order by id) from quote q),
        (select jsonb_agg(l order by id) from quote_line l),
        (select jsonb_agg(o order by id) from customer_order o),
        (select jsonb_agg(l order by id) from order_line l),
        (select jsonb_agg(e order by id) from order_event e),
        (select jsonb_agg(s order by location_id) from location_ordering_state s),
        (select jsonb_agg(case when $1 then to_jsonb(t)-'last_used_at' else to_jsonb(t) end order by id)
            from ordering_session t),
        (select jsonb_agg(case when id=$2 then to_jsonb(j)-
            array['status','attempts','claim_id','claim_expires_at','error_note','updated_at']
            else to_jsonb(j) end order by id) from job j)
    )::text"#).bind(allow_use).bind(running).fetch_one(c).await.unwrap()
}
async fn pending(db: &CopyDb, p: &Process, c: &mut Db) -> String {
    let t = ready(p).await;
    db.fixture("create function refuse() returns trigger language plpgsql as $$begin raise exception 'fixture';end$$; create trigger refuse before update on quote for each row when(new.outcome is not null) execute function refuse()").await;
    checked(send(p, &t), 500).await;
    exec(c, "drop trigger refuse on quote; drop function refuse()").await;
    yes(c,"select exists(select from quote q join job j on j.subject_id=q.id where q.first_confirmed_at is not null and q.status='current' and j.attempts=0)").await;
    t
}
fn logs(p: Process) -> Vec<Value> {
    let events = p.finish();
    let text = json!(events).to_string();
    for marker in [
        "NineFixture",
        "NineChanged",
        "4155550123",
        "4155550124",
        r#""yes""#,
        r#""no""#,
        "uncertain",
        "not_answered",
        "based_on_revision",
        "option_ids",
        "item_id",
        "allergy_answer",
        "pickup_name",
        "contact_number",
        "details_version",
        "private_link",
        "first_confirmed_at",
        "session/confirmation?",
    ] {
        assert!(!text.contains(marker))
    }
    for e in &events {
        let fields: &[&str] = match e["event"].as_str() {
            Some("started" | "stopped") => &["port"],
            Some("request") => &["request_id", "method", "route", "status", "duration_ms"],
            Some("request_failed") => &["request_id", "kind", "detail"],
            Some("health_failed") => &["request_id", "reason"],
            Some("job_failed") => &["job_id", "job_kind", "attempt", "kind", "detail", "final"],
            Some("sweep_failed") => {
                assert!(
                    e["quote_id"]
                        .as_str()
                        .is_some_and(|s| Uuid::parse_str(s).is_ok())
                );
                assert!(matches!(
                    (e["kind"].as_str(), e["level"].as_str()),
                    (Some("error" | "database"), Some("error"))
                        | (Some("unavailable"), Some("warn"))
                ));
                &["quote_id", "kind", "detail"]
            }
            _ => panic!("unexpected event"),
        };
        let obj = e.as_object().unwrap();
        assert!(obj.len() == fields.len() + 3);
        assert!(
            ["time", "level", "event"]
                .iter()
                .chain(fields)
                .all(|key| obj.contains_key(*key))
        );
        assert!(obj.values().all(|v| !v.is_object() && !v.is_array()));
    }
    events
}

#[tokio::test]
async fn record_once_repeat_and_reject_invalid() {
    let (_db, p, mut c) = lab(&[]).await;
    let other = start(&p, NIGHT).await;
    for t in ["", &other] {
        checked(send(&p, t), 401).await;
    }
    let empty = start(&p, ALL).await;
    assert_eq!(ok(send(&p, &empty)).await["outcome"], "incomplete");
    let t = ready(&p).await;
    for (rev, v) in [(1, 0), (2, 1)] {
        assert_eq!(ok(confirm(&p, &t, rev, v)).await["outcome"], "reconfirm");
    }
    for a in ["yes", "uncertain"] {
        let refusal = ready_at(&p, ALL, a).await;
        assert_eq!(ok(send(&p, &refusal)).await["outcome"], "needs_staff");
    }
    yes(
        &mut c,
        "select not exists(select from quote where first_confirmed_at is not null)",
    )
    .await;
    counts(&mut c, 0, 0, 2).await;
    let a = ok(send(&p, &t)).await;
    assert_eq!(a["order"]["number"], "001");
    yes(&mut c,"select q.first_confirmed_at<=o.accepted_at and q.confirmed_details_version=1 and q.confirmed_contact_number=o.contact_number and j.kind='complete_confirmation' and j.subject_kind='quote' from quote q join customer_order o on q.id=o.quote_id join job j on j.subject_id=q.id").await;
    let before = snapshot(&mut c).await;
    let mut tasks = vec![];
    for _ in 0..20 {
        tasks.push(tokio::spawn(ok(send(&p, &t))))
    }
    for task in tasks {
        assert_eq!(task.await.unwrap(), a)
    }
    assert!(before == snapshot(&mut c).await);
    counts(&mut c, 1, 1, 3).await;
    run(&p, 204).await;
    yes(&mut c, "select status='done' and attempts=1 from job").await;
    counts(&mut c, 1, 1, 3).await;
    logs(p);
}

// A tick can return while the runner's loop owns the pass.
async fn wait_for_jobs_done(c: &mut Db) {
    tokio::time::timeout(Duration::from_secs(4), async {
        while !sqlx::query_scalar::<_, bool>("select bool_and(status='done') from job")
            .fetch_one(&mut *c)
            .await
            .unwrap()
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("jobs did not finish");
}

#[tokio::test]
async fn recovered_decisions_and_superseded_jobs() {
    for (change, status) in [
        ("select 1", "accepted"),
        ("delete from service_period", "not_accepted"),
        ("update menu_item set is_staff_needed=true", "needs_staff"),
        ("update menu_item set base_price_cents=1300", "reconfirm"),
        (OLD, "expired"),
        ("select 2", "cart"),
    ] {
        let (db, p, mut c) = lab(&[]).await;
        if status == "needs_staff" {
            exec(&mut c, change).await;
        }
        let t = pending(&db, &p, &mut c).await;
        if status != "needs_staff" {
            exec(&mut c, change).await;
        }
        if status == "cart" {
            assert_eq!(ok(cart(&p, ALL, &t, 1, 112)).await["outcome"], "priced");
        }
        run(&p, 204).await;
        yes(&mut c, "select status='done' and attempts=1 from job").await;
        let state = get(&p, &t).await;
        if matches!(status, "cart" | "reconfirm") {
            assert!(state["last_outcome"].is_null());
            assert_eq!(state["quote"]["revision"], 2);
            counts(&mut c, 0, 1, 0).await;
            if status == "cart" {
                assert_eq!(ok(confirm(&p, &t, 2, 1)).await["outcome"], "accepted");
            }
        } else {
            assert_eq!(state["last_outcome"]["outcome"], status);
            counts(&mut c, i64::from(status == "accepted"), 1, 1).await;
        }
        if status == "cart" {
            // Finish revision two's own job before replaying revision one.
            run(&p, 204).await;
            wait_for_jobs_done(&mut c).await;
        }
        let state = get(&p, &t).await;
        // Keep the replay invisible to the loop until its baseline is captured.
        exec(&mut c, "begin").await;
        let job: Uuid = sqlx::query_scalar(
            "update job set status='pending',due_at=now()
            where subject_id=(select id from quote where revision=1) returning id",
        )
        .fetch_one(&mut c)
        .await
        .unwrap();
        let before = state_snapshot(&mut c, false, Some(job)).await;
        exec(&mut c, "commit").await;
        run(&p, 204).await;
        wait_for_jobs_done(&mut c).await;
        assert!(before == state_snapshot(&mut c, false, Some(job)).await);
        yes(&mut c,"select attempts=2 and claim_id is null and error_note is null from job where subject_id=(select id from quote where revision=1)").await;
        yes(&mut c, "select bool_and(status='done') from job").await;
        let current = get(&p, &t).await;
        assert_eq!(state["last_outcome"], current["last_outcome"]);
        assert!(state["quote"] == current["quote"]);
        logs(p);
    }
}
#[tokio::test]
async fn expiry_notice_and_intentional_review() {
    let (db, p, mut c) = lab(&[]).await;
    let t = pending(&db, &p, &mut c).await;
    for q in ["select 1", OLD] {
        exec(&mut c, q).await;
        let before = snapshot(&mut c).await;
        let v = get(&p, &t).await;
        assert!(v["last_outcome"].is_null());
        assert_eq!(v["notices"], json!([]));
        assert!(before == snapshot(&mut c).await);
    }
    let expired = json!({"outcome":"expired"});
    assert_eq!(ok(send(&p, &t)).await, expired);
    let before = snapshot(&mut c).await;
    assert_eq!(ok(send(&p, &t)).await, expired);
    let read = get(&p, &t).await;
    assert_eq!(
        read["last_outcome"],
        json!({"outcome":"expired","order":null,"reason":null,"revision":1})
    );
    assert_eq!(
        read["notices"],
        json!([{"kind":"staff_callback","text":"Simulated: staff would be asked to call the customer. Nothing was created."}])
    );
    assert!(before == snapshot(&mut c).await);
    run(&p, 204).await;
    assert_eq!(ok(send(&p, &t)).await, expired);
    counts(&mut c, 0, 1, 1).await;
    yes(&mut c,"select status='confirmation_expired' and outcome='expired' and outcome_reason is null and decided_at>=first_confirmed_at+interval '120 seconds' and decided_contact_number=confirmed_contact_number from quote").await;
    let b = snapshot(&mut c).await;
    assert_eq!(ok(cart(&p, ALL, &t, 0, 105)).await["outcome"], "stale");
    assert!(b == snapshot(&mut c).await);
    assert_eq!(ok(cart(&p, ALL, &t, 1, 105)).await["quote"]["revision"], 2);
    assert_eq!(get(&p, &t).await["notices"], json!([]));
    assert_eq!(ok(confirm(&p, &t, 2, 1)).await["outcome"], "accepted");
    yes(
        &mut c,
        "select count(distinct first_confirmed_at)=2 from quote",
    )
    .await;
    counts(&mut c, 1, 2, 2).await;
}

#[tokio::test]
async fn details_copy_priority_and_mismatched_retry() {
    for v in [0, 1, 2, i32::MAX, 3, 4, 5] {
        let (db, p, mut c) = lab(&[(ADDRESS, "2")]).await;
        let t = pending(&db, &p, &mut c).await;
        if matches!(v, 0 | 2 | i32::MAX) {
            exec(
                &mut c,
                "update quote set first_confirmed_at=now()-interval '100 seconds'",
            )
            .await;
            assert_eq!(ok(confirm(&p, &t, 1, v)).await["outcome"], "accepted");
            yes(&mut c, "select confirmed_details_version=1 from quote").await;
            logs(p);
            continue;
        }
        ok(api(&p, ALL, Method::PUT, "/details", &t).json(
            &json!({"details_version":1,"pickup_name":"NineChanged","contact_number":"4155550124"}),
        ))
        .await;
        if v == 3 {
            exec(&mut c, OLD).await
        }
        if v == 4 {
            exec(&mut c, "delete from service_period").await
        }
        let a = ok(confirm(&p, &t, 1, if v == 1 { 1 } else { 2 })).await;
        if v == 3 {
            assert_eq!(a["outcome"], "expired");
            yes(&mut c,"select decided_contact_number=confirmed_contact_number and right(decided_contact_number,4)='0123' from quote").await;
            logs(p);
            continue;
        }
        assert_eq!(a["outcome"], "reconfirm");
        assert_eq!(a["changed"], json!(["details"]));
        assert_eq!(a["quote"]["revision"], 2);
        yes(&mut c,"select a.status='superseded' and a.confirmed_details_version=1 and a.first_confirmed_at is not null and right(a.confirmed_contact_number,4)='0123' and b.status='current' and b.first_confirmed_at is null and (a.subtotal_cents,a.taxable_subtotal_cents,a.tax_cents,a.total_cents)=(b.subtotal_cents,b.taxable_subtotal_cents,b.tax_cents,b.total_cents) and to_jsonb(x)-'id'-'quote_id'=to_jsonb(y)-'id'-'quote_id' from quote a join quote b on a.revision=1 and b.revision=2 join quote_line x on x.quote_id=a.id join quote_line y on y.quote_id=b.id").await;
        assert_eq!(
            ok(send(&p, &t)).await["changed"],
            json!(["revision", "details"])
        );
        if v != 4 {
            assert_eq!(ok(confirm(&p, &t, 2, 2)).await["outcome"], "accepted");
            yes(&mut c,"select pickup_name='NineChanged' and confirmed_details_version=2 and first_confirmed_at>(select first_confirmed_at from quote where revision=1) from customer_order join quote on quote.id=quote_id").await;
            counts(&mut c, 1, 2, 1).await;
            checked(send(&p, &ready(&p).await), 429).await;
        }
        logs(p);
    }
}
#[tokio::test]
async fn job_retry_inactive_and_abandoned() {
    for mode in ["failure", "inactive", "abandoned", "exhausted"] {
        let (db, p, mut c) = lab(&[]).await;
        let _t = pending(&db, &p, &mut c).await;
        match mode{
   "failure"=>db.fixture(REJECT).await,
   "inactive"=>exec(&mut c,"update location set status='inactive'").await,
   "abandoned"=>exec(&mut c,"update job set attempts=5,claim_id=uuidv7(),claim_expires_at=now()-interval '1 second'").await,
   _=>{exec(&mut c,EXHAUSTED).await;exec(&mut c,"update quote set first_confirmed_at=now()-interval '100 seconds'").await;}
  }
        run(&p, 204).await;
        counts(&mut c, 0, 1, 0).await;
        match mode {
            "failure" => {
                yes(&mut c,"select status='pending' and attempts=1 and error_note='database:P0001' from job").await;
                exec(&mut c, RESTORE).await;
            }
            "inactive" => {
                yes(
                    &mut c,
                    "select error_note='error:location_inactive' and attempts=1 from job",
                )
                .await
            }
            "abandoned" => {
                yes(
                    &mut c,
                    "select status='failed' and error_note='abandoned' from job",
                )
                .await
            }
            _ => {}
        }
        if mode != "failure" {
            exec(&mut c, OLD).await;
        }
        exec(&mut c, DUE).await;
        run(&p, 204).await;
        if matches!(mode, "failure" | "inactive") {
            wait_for_jobs_done(&mut c).await;
        }
        let before = state_snapshot(&mut c, false, None).await;
        run(&p, 204).await;
        assert!(before == state_snapshot(&mut c, false, None).await);
        counts(&mut c, i64::from(mode == "failure"), 1, 1).await;
        if matches!(mode, "failure" | "inactive") {
            yes(&mut c, "select status='done' and attempts=2 from job").await;
        }
        if mode != "failure" {
            yes(&mut c, "select outcome='expired' from quote").await;
        }
        logs(p);
    }
}

#[tokio::test]
async fn incompatible_role_defaults_fail_closed_and_recover() {
    for limit in ["short", "long"] {
        let (db, first, mut c) = lab(&[(ADDRESS, "1")]).await;
        let t = pending(&db, &first, &mut c).await;
        let fresh = ready(&first).await;
        exec(&mut c, OLD).await;
        drop(first);
        let mut admin = db.app().await;
        exec(&mut admin,if limit=="short"{"do $$begin execute format('alter role ls_app in database %I set transaction_timeout=1000',current_database());end$$"}else{"do $$begin execute format('alter role ls_app in database %I set transaction_timeout=10000',current_database());end$$"}).await;
        let p = program(
            &db,
            &[(ADDRESS, "1"), (BUDGET, "3000"), ("DB_POOL_MAX", "1")],
        );
        let b = snapshot(&mut c).await;
        let uses: Vec<chrono::DateTime<chrono::Utc>> =
            sqlx::query_scalar("select last_used_at from ordering_session order by id")
                .fetch_all(&mut c)
                .await
                .unwrap();
        for token in [&fresh, &t] {
            checked(send(&p, token), 503).await;
        }
        assert!(b == snapshot(&mut c).await);
        assert_eq!(
            uses,
            sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
                "select last_used_at from ordering_session order by id"
            )
            .fetch_all(&mut c)
            .await
            .unwrap()
        );
        assert!(get(&p, &t).await["last_outcome"].is_null());
        run(&p, 503).await;
        yes(
            &mut c,
            "select status='pending' and attempts=1 and error_note='unavailable:none' from job",
        )
        .await;
        counts(&mut c, 0, 1, 0).await;
        let mut fresh_db = db.app().await;
        assert_eq!(
            sqlx::query_scalar::<_, String>("show transaction_timeout")
                .fetch_one(&mut fresh_db)
                .await
                .unwrap(),
            if limit == "short" { "1s" } else { "10s" }
        );
        fresh_db.close().await.unwrap();
        // Force the same refill the runner can make after the sweep. C7 is
        // unprotected, so the one-slot pool now holds the old role default.
        assert!(get(&p, &t).await["last_outcome"].is_null());
        exec(&mut admin,"do $$begin execute format('alter role ls_app in database %I reset transaction_timeout',current_database());end$$").await;
        // Retire that session only in this clone. Keep the process and its
        // address counter, and wait for termination before the next tick.
        yes(
            &mut admin,
            "select bool_and(pg_terminate_backend(pid, 5000)) from pg_stat_activity
             where datname=current_database() and datname ~ '^ls_test_[0-9a-f]{32}$'
             and usename='ls_app' and pid<>pg_backend_pid()",
        )
        .await;
        run(&p, 204).await;
        yes(
            &mut c,
            "select outcome is not distinct from 'expired' from quote where first_confirmed_at is not null",
        )
        .await;
        counts(&mut c, 0, 1, 1).await;
        let expired = snapshot(&mut c).await;
        assert_eq!(ok(send(&p, &t)).await["outcome"], "expired");
        assert!(expired == snapshot(&mut c).await);
        assert_eq!(ok(send(&p, &fresh)).await["outcome"], "accepted");
        checked(send(&p, &ready(&p).await), 429).await;
        counts(&mut c, 1, 2, 2).await;
        let lines = logs(p);
        for (event, n) in [
            ("request_failed", 3),
            ("sweep_failed", 1),
            ("job_failed", 1),
        ] {
            assert_eq!(
                lines
                    .iter()
                    .filter(|e| e["event"] == event
                        && e["kind"] == "unavailable"
                        && e["detail"] == "timeout_setting")
                    .count(),
                n
            );
        }
    }
}

async fn hold(c: &mut Db, q: &'static str) {
    exec(c, "begin").await;
    exec(c, q).await;
}
async fn waiting(c: &mut Db, count: i64) -> Vec<i32> {
    tokio::time::timeout(Duration::from_secs(4),async{
    loop{
        sqlx::query("select pg_stat_clear_snapshot()").execute(&mut *c).await.unwrap();
        let ids:Vec<i32>=sqlx::query_scalar("select distinct pid from pg_locks where not granted and pid in(select pid from pg_stat_activity where datname=current_database() and usename='ls_app')").fetch_all(&mut *c).await.unwrap();
        if ids.len() as i64>=count{return ids}
        tokio::task::yield_now().await;
    }
 }).await.expect("operation did not reach database lock")
}
async fn clock(c: &mut Db) -> chrono::DateTime<chrono::Utc> {
    sqlx::query_scalar("select clock_timestamp()")
        .fetch_one(c)
        .await
        .unwrap()
}
async fn elapsed(c: &mut Db, ms: i64) {
    let start = clock(c).await;
    tokio::time::timeout(Duration::from_secs(4), async {
        while (clock(c).await - start).num_milliseconds() < ms {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
}
async fn no_locks(c: &mut Db) {
    yes(c,"select not exists(select from pg_locks l join pg_stat_activity a using(pid) where a.datname=current_database() and a.usename='ls_app' and (not l.granted or l.relation in ('ordering_session'::regclass,'quote'::regclass,'customer_order'::regclass,'job'::regclass,'location_ordering_state'::regclass,'order_event'::regclass,'order_line'::regclass,'quote_line'::regclass)))").await;
}
#[tokio::test]
async fn deadline_before_and_after_record_and_shared_waits() {
    for mode in ["session", "allergy", "order", "two", "job"] {
        let (db, p, mut c) = lab(&[(ADDRESS, "1"), (BUDGET, "500")]).await;
        let pre = matches!(mode, "session" | "allergy");
        let t = ready_at(&p, ALL, if mode == "allergy" { "yes" } else { "no" }).await;
        let mut other = Db::connect(&db.url("MIGRATION_DATABASE_URL"))
            .await
            .unwrap();
        if mode == "two" {
            hold(&mut other, SESSION).await
        }
        hold(
            &mut c,
            match mode {
                "session" => SESSION,
                "allergy" => "lock table location_ordering_state in share mode",
                _ => ORDER,
            },
        )
        .await;
        let start = Instant::now();
        let task = tokio::spawn(checked(send(&p, &t), if pre { 503 } else { 200 }));
        if mode == "two" {
            waiting(&mut other, 1).await;
            elapsed(&mut other, 300).await;
            exec(&mut other, "commit").await;
        }
        waiting(&mut c, 1).await;
        let v = task.await.unwrap();
        // 200 ms margin, smaller than the first wait in the split-budget case.
        assert!((440..700).contains(&start.elapsed().as_millis()));
        no_locks(&mut other).await;
        counts(&mut other, 0, i64::from(!pre), 0).await;
        exec(&mut c, "commit").await;
        if !pre {
            assert_eq!(v, json!({"outcome":"processing","retry_after_seconds":2}));
            yes(
                &mut c,
                "select first_confirmed_at is not null and outcome is null from quote",
            )
            .await;
        }
        if mode == "job" {
            run(&p, 204).await;
        } else {
            assert_eq!(
                ok(send(&p, &t)).await["outcome"],
                if mode == "allergy" {
                    "needs_staff"
                } else {
                    "accepted"
                }
            );
        }
        counts(
            &mut c,
            i64::from(mode != "allergy"),
            i64::from(mode != "allergy"),
            1,
        )
        .await;
        let events = logs(p);
        assert_eq!(
            events
                .iter()
                .filter(|e| e["event"] == "request_failed"
                    && e["kind"] == "status"
                    && e["detail"] == "503")
                .count(),
            usize::from(pre)
        );
    }
}
#[tokio::test]
async fn pool_wait_is_inside_budget() {
    let (_db, p, mut c) = lab(&[(BUDGET, "500"), ("DB_POOL_MAX", "1")]).await;
    let t = ready(&p).await;
    hold(&mut c, SESSION).await;
    let req = api(&p, ALL, Method::GET, "", &t);
    let read = tokio::spawn(ok(req));
    waiting(&mut c, 1).await;
    let start = Instant::now();
    checked(send(&p, &t), 503).await;
    assert!(start.elapsed() < Duration::from_millis(750));
    exec(&mut c, "commit").await;
    read.await.unwrap();
    counts(&mut c, 0, 0, 0).await;
}
async fn record_identity(c: &mut Db) -> (chrono::DateTime<chrono::Utc>, Uuid) {
    let rows = sqlx::query_as(
        "select q.first_confirmed_at, j.id from quote q join job j on j.subject_id=q.id
         where j.kind='complete_confirmation' and j.subject_kind='quote'",
    )
    .fetch_all(c)
    .await
    .unwrap();
    assert_eq!(rows.len(), 1);
    rows[0]
}

#[tokio::test]
async fn concurrent_pending_retries_preserve_record_and_job() {
    let (db, p, mut c) = lab(&[(ADDRESS, "1")]).await;
    // Fail only the decision, so every repeat must go through D4 again.
    db.fixture(BLOCK_DECISION).await;
    let t = pending_at(&p, ALL).await;
    let original = record_identity(&mut c).await;
    hold(&mut c, SESSION).await;
    let mut requests = vec![];
    for _ in 0..20 {
        requests.push(tokio::spawn(checked(send(&p, &t), 500)));
    }
    waiting(&mut c, 2).await;
    exec(&mut c, "commit").await;
    for request in requests {
        request.await.unwrap();
        assert!(original == record_identity(&mut c).await);
    }
    counts(&mut c, 0, 1, 0).await;
    yes(
        &mut c,
        "select status='current' and outcome is null from quote",
    )
    .await;
    exec(&mut c, ALLOW_DECISION).await;
    assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
    assert!(original == record_identity(&mut c).await);
    run(&p, 204).await;
    assert!(original == record_identity(&mut c).await);
    yes(&mut c, "select status='done' and attempts=1 from job").await;
    counts(&mut c, 1, 1, 1).await;
}

#[tokio::test]
async fn retry_twenty_times_keeps_one_allowance_and_one_job() {
    let (_db, p, mut c) = lab(&[(BUDGET, "250"), (ADDRESS, "1")]).await;
    let t = ready(&p).await;
    hold(&mut c, ORDER).await;
    let mut original = None;
    for _ in 0..20 {
        let waiting_request = tokio::spawn(ok(send(&p, &t)));
        waiting(&mut c, 1).await;
        // The attempt cannot reach this lock until the record has committed.
        let current = record_identity(&mut c).await;
        assert!(*original.get_or_insert(current) == current);
        assert_eq!(
            waiting_request.await.unwrap(),
            json!({"outcome":"processing","retry_after_seconds":2})
        );
        assert!(Some(record_identity(&mut c).await) == original);
    }
    exec(&mut c, "commit").await;
    run(&p, 204).await;
    assert!(Some(record_identity(&mut c).await) == original);
    checked(send(&p, &ready(&p).await), 429).await;
    counts(&mut c, 1, 1, 1).await;
    logs(p);
}
#[tokio::test]
async fn expiry_and_allergy_clock_follow_location_lock() {
    for allergy in [false, true] {
        let (db, p, mut c) = lab(&[]).await;
        let t = if allergy {
            exec(&mut c,"insert into location_ordering_state(restaurant_id,location_id) select restaurant_id,id from location where public_code='all-hours'").await;
            ready_at(&p, ALL, "yes").await
        } else {
            let t = pending(&db, &p, &mut c).await;
            exec(
                &mut c,
                "update quote set first_confirmed_at=clock_timestamp()-interval '119 seconds'",
            )
            .await;
            t
        };
        hold(&mut c, LOCATION).await;
        let request = tokio::spawn(ok(send(&p, &t)));
        waiting(&mut c, 1).await;
        if !allergy {
            elapsed(&mut c, 2000).await;
        }
        let before = clock(&mut c).await;
        exec(&mut c, "commit").await;
        assert_eq!(
            request.await.unwrap()["outcome"],
            if allergy { "needs_staff" } else { "expired" }
        );
        assert!(
            sqlx::query_scalar::<_, bool>("select decided_at>$1 from quote")
                .bind(before)
                .fetch_one(&mut c)
                .await
                .unwrap()
        );
    }
}

#[tokio::test]
async fn inactive_while_waiting_rolls_back_the_record() {
    let (_db, p, mut c) = lab(&[(ADDRESS, "1")]).await;
    let t = ready(&p).await;
    exec(
        &mut c,
        "insert into location_ordering_state(restaurant_id,location_id)
        select restaurant_id,id from location where public_code='all-hours'",
    )
    .await;
    let before = state_snapshot(&mut c, false, None).await;
    hold(&mut c, LOCATION).await;
    let request = tokio::spawn(checked(send(&p, &t), 404));
    waiting(&mut c, 1).await;
    // The fixture changes only location.status, outside the business snapshot.
    exec(
        &mut c,
        "update location set status='inactive' where public_code='all-hours'; commit",
    )
    .await;
    request.await.unwrap();
    assert!(before == state_snapshot(&mut c, false, None).await);
    exec(
        &mut c,
        "update location set status='active' where public_code='all-hours'",
    )
    .await;
    assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
    checked(send(&p, &ready(&p).await), 429).await;
}

#[tokio::test]
async fn number_and_address_refusals_leave_every_record_unchanged() {
    for number in [true, false] {
        let limits = if number {
            [(NUMBER, "1"), (ADDRESS, "2")]
        } else {
            [(NUMBER, "2"), (ADDRESS, "1")]
        };
        let (_db, p, mut c) = lab(&limits).await;
        assert_eq!(ok(send(&p, &ready(&p).await)).await["outcome"], "accepted");
        let t = ready(&p).await;
        let before = state_snapshot(&mut c, false, None).await;
        checked(send(&p, &t), 429).await;
        assert!(before == state_snapshot(&mut c, false, None).await);
        if number {
            // Age only the first record. The refused request must have
            // left the second address allowance available.
            exec(
                &mut c,
                "update quote set first_confirmed_at=first_confirmed_at-interval '11 minutes'
                where first_confirmed_at is not null",
            )
            .await;
            assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
        }
    }
}

#[tokio::test]
async fn commit_errors_and_deadlines_keep_the_correct_allowance() {
    for record in [false, true] {
        for slow in [false, true] {
            let (db, p, mut c) =
                lab(&[(ADDRESS, if slow { "2" } else { "1" }), (BUDGET, "500")]).await;
            let t = ready(&p).await;
            db.fixture(if slow{"create function refuse() returns trigger language plpgsql as $$begin perform pg_sleep(2);return null;end$$"}else{"create function refuse() returns trigger language plpgsql as $$begin raise exception 'rejected';end$$"}).await;
            exec(&mut c,if record{"create constraint trigger refuse after insert on job deferrable initially deferred for each row execute function refuse()"}else{"create constraint trigger refuse after insert on order_event deferrable initially deferred for each row execute function refuse()"}).await;
            let before = state_snapshot(&mut c, false, None).await;
            let start = Instant::now();
            let v = checked(
                send(&p, &t),
                if !slow {
                    500
                } else if record {
                    503
                } else {
                    200
                },
            )
            .await;
            if record && !slow {
                assert!(before == state_snapshot(&mut c, false, None).await);
            }
            if slow {
                assert!((440..750).contains(&start.elapsed().as_millis()));
                if !record {
                    assert_eq!(v["outcome"], "processing")
                }
            }
            exec(
                &mut c,
                if record {
                    "drop trigger refuse on job"
                } else {
                    RESTORE
                },
            )
            .await;
            let exists: bool =
                sqlx::query_scalar("select first_confirmed_at is not null from quote")
                    .fetch_one(&mut c)
                    .await
                    .unwrap();
            if !slow || !record {
                assert_ne!(exists, record)
            }
            let orders: i64 = sqlx::query_scalar("select count(*) from customer_order")
                .fetch_one(&mut c)
                .await
                .unwrap();
            if !slow || record {
                assert_eq!(orders, 0)
            }
            counts(&mut c, orders, i64::from(exists), orders).await;
            assert_eq!(ok(send(&p, &t)).await["order"]["number"], "001");
            counts(&mut c, 1, 1, 1).await;
            if slow && exists {
                assert_eq!(ok(send(&p, &ready(&p).await)).await["outcome"], "accepted");
            }
            checked(send(&p, &ready(&p).await), 429).await;
            let events = logs(p);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "request_failed")
                    .count(),
                usize::from(record || !slow)
            );
        }
    }
}

#[tokio::test]
async fn interrupted_request_or_job_recovers_once() {
    for mode in ["request", "job", "expired"] {
        let (db, mut p, mut c) = lab(&[]).await;
        let t = if mode == "request" {
            ready(&p).await
        } else {
            pending(&db, &p, &mut c).await
        };
        hold(&mut c, ORDER).await;
        let req = if mode == "request" {
            send(&p, &t)
        } else {
            tick(&p)
        };
        let call = tokio::spawn(req.send());
        let ids = waiting(&mut c, 1).await;
        p.child.0.kill().unwrap();
        p.child.0.wait().unwrap();
        exec(&mut c, "commit").await;
        assert!(call.await.unwrap().is_err());
        tokio::time::timeout(Duration::from_secs(5), async {
            while sqlx::query_scalar::<_, bool>(
                "select exists(select from pg_stat_activity where pid=any($1))",
            )
            .bind(&ids)
            .fetch_one(&mut c)
            .await
            .unwrap()
            {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        counts(&mut c, 0, 1, 0).await;
        if mode != "request" {
            yes(
                &mut c,
                "select attempts=1 and status='pending' and claim_expires_at>now() from job",
            )
            .await;
            exec(
                &mut c,
                "update job set claim_expires_at=now()-interval '1 second'",
            )
            .await;
        }
        if mode == "expired" {
            exec(&mut c, OLD).await
        }
        let p = program(&db, &[]);
        run(&p, 204).await;
        if mode == "request" {
            yes(&mut c, "select status='done' and attempts=1 from job").await;
        } else {
            yes(&mut c, "select status='done' and attempts=2 from job").await;
        }
        let v = ok(send(&p, &t)).await;
        if mode == "expired" {
            assert_eq!(v["outcome"], "expired")
        } else {
            assert_eq!(v["order"]["number"], "001")
        }
        counts(&mut c, i64::from(mode != "expired"), 1, 1).await;
    }
}

async fn pending_at(p: &Process, code: &str) -> String {
    let t = ready_at(p, code, "no").await;
    checked(
        api(p, code, Method::POST, "/confirmation", &t)
            .json(&json!({"revision":1,"details_version":1})),
        500,
    )
    .await;
    t
}
const BLOCK_DECISION: &str = "create function refuse() returns trigger language plpgsql as $$begin raise exception 'fixture';end$$;create trigger refuse before update on quote for each row when(new.outcome is not null) execute function refuse()";
const ALLOW_DECISION: &str = "drop trigger refuse on quote; drop function refuse()";
#[tokio::test]
async fn decided_confirmations_use_one_number_allowance_each() {
    let (_db, p, mut c) = lab(&[]).await;
    // Decide each record before the next count, including the fifth.
    for _ in 0..5 {
        assert_eq!(ok(send(&p, &ready(&p).await)).await["outcome"], "accepted");
    }
    checked(send(&p, &ready(&p).await), 429).await;
    counts(&mut c, 5, 5, 5).await;
}

#[tokio::test]
async fn five_count_once_and_a_sixth_never_creates_a_job() {
    let (db, p, mut c) = lab(&[]).await;
    db.fixture(BLOCK_DECISION).await;
    let mut ts = vec![];
    for _ in 0..5 {
        ts.push(pending_at(&p, ALL).await);
    }
    exec(&mut c, ALLOW_DECISION).await;
    let sixth = ready(&p).await;
    checked(send(&p, &sixth), 429).await;
    counts(&mut c, 0, 5, 0).await;
    assert_eq!(ok(send(&p, &ts[0])).await["outcome"], "accepted");
    exec(&mut c,"update quote set first_confirmed_at=now()-interval '121 seconds' where id=(select id from quote order by id offset 1 limit 1)").await;
    assert_eq!(ok(send(&p, &ts[1])).await["outcome"], "expired");
    ok(api(&p, ALL, Method::PUT, "/details", &ts[2])
        .json(&json!({"details_version":1,"pickup_name":"Changed"})))
    .await;
    assert_eq!(ok(send(&p, &ts[2])).await["changed"], json!(["details"]));
    ok(cart(&p, ALL, &ts[3], 1, 112)).await;
    exec(&mut c, "update menu_item set base_price_cents=1300").await;
    assert_eq!(ok(send(&p, &ts[4])).await["outcome"], "reconfirm");
    checked(send(&p, &sixth), 429).await;
    exec(
        &mut c,
        "update quote set first_confirmed_at=first_confirmed_at-interval '11 minutes'",
    )
    .await;
    run(&p, 204).await;
    counts(&mut c, 1, 5, 2).await;
    yes(&mut c,"select first_confirmed_at is null and outcome is null from quote where revision=1 order by id desc limit 1").await;
}
#[tokio::test]
async fn general_limit_does_not_cancel_durable_work() {
    let (db, p, mut c) = lab(&[(GENERAL, "4")]).await;
    let t = pending(&db, &p, &mut c).await;
    let before = snapshot(&mut c).await;
    checked(send(&p, &t), 429).await;
    assert!(before == snapshot(&mut c).await);
    run(&p, 204).await;
    counts(&mut c, 1, 1, 1).await;
}

#[tokio::test]
async fn sweep_page_boundary_and_progress_past_persistent_failures() {
    for bad in [0, 1, 101] {
        let (db, p, mut c) = lab(&[(ADDRESS, "200"), (NUMBER, "200")]).await;
        db.fixture(BLOCK_DECISION).await;
        for i in 0..if bad == 101 { 102 } else { 101 } {
            pending_at(&p, if i < bad { NIGHT } else { ALL }).await;
        }
        exec(&mut c, ALLOW_DECISION).await;
        exec(&mut c, OLD).await;
        exec(&mut c, EXHAUSTED).await;
        if bad > 0 {
            exec(&mut c,"delete from location_ordering_state where location_id=(select id from location where public_code='night-owl')").await;
        }
        run(&p, if bad > 0 { 500 } else { 204 }).await;
        counts(
            &mut c,
            0,
            if bad == 101 { 102 } else { 101 },
            100 - bad.min(100),
        )
        .await;
        run(&p, if bad == 101 { 500 } else { 204 }).await;
        counts(
            &mut c,
            0,
            if bad == 101 { 102 } else { 101 },
            if bad == 101 { 1 } else { 101 - bad },
        )
        .await;
        if bad == 101 {
            run(&p, 500).await;
        }
        let failed_ids: Vec<Uuid> =
            sqlx::query_scalar("select id from quote where outcome is null")
                .fetch_all(&mut c)
                .await
                .unwrap();
        assert_eq!(failed_ids.len() as i64, bad);
        let ev = logs(p);
        assert_eq!(
            ev.iter().filter(|e| e["event"] == "request_failed").count(),
            match bad {
                0 => 101,
                1 => 102,
                _ => 105,
            }
        );
        let lines: Vec<_> = ev.iter().filter(|e| e["event"] == "sweep_failed").collect();
        assert_eq!(lines.len(), if bad == 101 { 201 } else { bad as usize });
        for line in lines {
            assert_eq!(line["kind"], "error");
            assert_eq!(line["detail"], "cannot_decide");
            assert!(
                failed_ids
                    .iter()
                    .any(|id| line["quote_id"] == id.to_string())
            );
        }
    }
}
#[tokio::test]
async fn overdue_lookup_and_isolated_completion() {
    for sweep in [false, true] {
        let (db, p, mut c) = lab(&[(ADDRESS, "100"), (NUMBER, "100")]).await;
        db.fixture(BLOCK_DECISION).await;
        let a = pending_at(&p, ALL).await;
        pending_at(&p, NIGHT).await;
        exec(&mut c, ALLOW_DECISION).await;
        if !sweep {
            exec(&mut c,"delete from service_period; insert into service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute) select restaurant_id,id,i,0,1440,0,1440 from location cross join generate_series(1,7) i").await;
            run(&p, 204).await;
            yes(&mut c,"select count(distinct restaurant_id)=2 and min(order_number)=1 and max(order_number)=1 from customer_order").await;
            continue;
        }
        let extra = pending(&db, &p, &mut c).await;
        ok(cart(&p, ALL, &extra, 1, 112)).await;
        let decided = ready(&p).await;
        ok(send(&p, &decided)).await;
        exec(
            &mut c,
            "update quote set first_confirmed_at=first_confirmed_at-interval '121 seconds'",
        )
        .await;
        pending(&db, &p, &mut c).await;
        exec(&mut c, EXHAUSTED).await;
        let mut app = db.app().await;
        let ids: Vec<(Uuid, Uuid, Uuid)> =
            sqlx::query_as("select * from overdue_confirmations(interval '120 seconds',null)")
                .fetch_all(&mut app)
                .await
                .unwrap();
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0].1, ids[1].1);
        yes(&mut app, "select not exists(select from quote)").await;
        for (i, (id, r, _)) in ids.iter().enumerate() {
            sqlx::query("select set_config('app.restaurant_id',$1,false)")
                .bind(r.to_string())
                .execute(&mut app)
                .await
                .unwrap();
            assert!(
                sqlx::query_scalar::<_, bool>(
                    "select bool_and(restaurant_id=$1) and bool_or(id=$2) from quote"
                )
                .bind(r)
                .bind(id)
                .fetch_one(&mut app)
                .await
                .unwrap()
            );
            let tail: Vec<Uuid> = sqlx::query_scalar(
                "select quote_id from overdue_confirmations(interval '120 seconds',$1)",
            )
            .bind(id)
            .fetch_all(&mut app)
            .await
            .unwrap();
            assert_eq!(tail, ids[i + 1..].iter().map(|v| v.0).collect::<Vec<_>>());
        }
        run(&p, 204).await;
        yes(&mut c,"select count(distinct restaurant_id)=2 and count(*)=2 from quote where outcome='expired'").await;
        assert_eq!(ok(send(&p, &a)).await["outcome"], "expired");
    }
}

#[tokio::test]
async fn quote_constraints_refuse_partial_or_contradictory_history() {
    let (_db, p, mut c) = lab(&[]).await;
    ready(&p).await;
    for q in [
        "update quote set first_confirmed_at=now(),confirmed_contact_number='+14155550123'",
        "update quote set first_confirmed_at=now(),confirmed_details_version=1",
        "update quote set outcome='expired',status='not_accepted',decided_at=now(),decided_contact_number='+14155550123'",
        "update quote set outcome='expired',status='confirmation_expired',decided_at=now(),decided_contact_number='+14155550123'",
        "update quote set outcome='expired',status='confirmation_expired',decided_at=now(),decided_contact_number='+14155550123',first_confirmed_at=now(),confirmed_details_version=1,confirmed_contact_number='+14155550123',outcome_reason='allergy'",
    ] {
        let e = sqlx::query(q).execute(&mut c).await.unwrap_err();
        assert_eq!(
            e.as_database_error().unwrap().code().as_deref(),
            Some("23514")
        );
    }
}

#[tokio::test]
async fn simultaneous_request_job_and_sweeps_decide_once() {
    for mode in ["order", "expiry", "sweeps"] {
        let (db, p, mut c) = lab(&[]).await;
        let t = pending(&db, &p, &mut c).await;
        if mode != "order" {
            exec(&mut c, OLD).await
        }
        if mode == "sweeps" {
            exec(&mut c, EXHAUSTED).await
        }
        hold(&mut c, SESSION).await;
        let a = tokio::spawn(tick(&p).send());
        let b = tokio::spawn(
            if mode == "sweeps" {
                tick(&p)
            } else {
                send(&p, &t)
            }
            .send(),
        );
        waiting(&mut c, 2).await;
        exec(&mut c, "commit").await;
        assert_eq!(a.await.unwrap().unwrap().status(), 204);
        let response = b.await.unwrap().unwrap();
        if mode == "sweeps" {
            assert_eq!(response.status(), 204)
        } else {
            assert_eq!(response.status(), 200);
            let v: Value = response.json().await.unwrap();
            if mode == "order" {
                assert_eq!(v["order"]["number"], "001")
            } else {
                assert_eq!(v["outcome"], "expired")
            }
            yes(&mut c, "select status='done' and attempts=1 from job").await;
        }
        counts(&mut c, i64::from(mode == "order"), 1, 1).await;
    }
}
#[tokio::test]
async fn busy_pass_does_not_prevent_another_calls_sweep() {
    let (db, p, mut c) = lab(&[]).await;
    db.fixture(BLOCK_DECISION).await;
    pending_at(&p, NIGHT).await;
    exec(&mut c, OLD).await;
    exec(&mut c, EXHAUSTED).await;
    pending_at(&p, ALL).await;
    exec(&mut c, ALLOW_DECISION).await;
    hold(&mut c, ORDER).await;
    let call = tokio::spawn(tick(&p).send());
    waiting(&mut c, 1).await;
    tokio::time::timeout(Duration::from_secs(2), run(&p, 204))
        .await
        .unwrap();
    yes(
        &mut c,
        "select count(*)=1 from quote where outcome='expired'",
    )
    .await;
    exec(&mut c, "commit").await;
    assert_eq!(call.await.unwrap().unwrap().status(), 204);
    counts(&mut c, 1, 2, 2).await;
}

#[tokio::test]
async fn one_sweep_budget_and_resume_after_a_cut() {
    use logicshades::{
        config::Config,
        db::Database,
        http,
        jobs::{Registry, Runner},
    };
    use tower::ServiceExt;
    for split in [false, true] {
        let (db, p, mut c) = lab(&[]).await;
        db.fixture(BLOCK_DECISION).await;
        for _ in 0..2 {
            pending_at(&p, ALL).await;
        }
        exec(&mut c, ALLOW_DECISION).await;
        exec(&mut c, OLD).await;
        exec(&mut c, EXHAUSTED).await;
        let mut cfg = Config::parse(|name| {
            Ok(match name {
                "APP_ENV" => Some("local".into()),
                "PRIVATE_LINK_KEY" => Some("0".repeat(64)),
                "DATABASE_URL" => Some(db.url(name)),
                "TICK_SECRET" => Some("a".repeat(64)),
                _ => None,
            })
        })
        .unwrap();
        cfg.sweep_limit = Duration::from_millis(800);
        let store = Database::new(&cfg, &[]);
        let mut kinds = Registry::default();
        kinds
            .register("complete_confirmation", |_| async {
                panic!("exhausted job ran")
            })
            .unwrap();
        let r = Runner::new(store.clone(), cfg.jobs, kinds).unwrap();
        let app = http::router(store, r, Router::new(), Router::new(), &cfg);
        let call = || {
            app.clone().oneshot(
                axum::http::Request::post("/internal/tick")
                    .header("x-ls-tick-secret", "a".repeat(64))
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
        };
        let mut other = Db::connect(&db.url("MIGRATION_DATABASE_URL"))
            .await
            .unwrap();
        let mut observer = Db::connect(&db.url("MIGRATION_DATABASE_URL"))
            .await
            .unwrap();
        hold(&mut c,"select id from ordering_session where id=(select ordering_session_id from quote order by id limit 1) for update").await;
        if split {
            hold(&mut other,"select id from ordering_session where id=(select ordering_session_id from quote order by id desc limit 1) for update").await;
        }
        let logs = Logs::default();
        let _capture = logs.capture();
        let start = Instant::now();
        let held = async {
            waiting(&mut observer, 1).await;
            if split {
                elapsed(&mut observer, 400).await;
                exec(&mut c, "commit").await;
                waiting(&mut observer, 1).await;
            }
        };
        let (reply, ()) = tokio::join!(call(), held);
        assert_eq!(reply.unwrap().status(), 500);
        // 250 ms margin is smaller than the first 400 ms wait.
        assert!((730..1050).contains(&start.elapsed().as_millis()));
        no_locks(&mut observer).await;
        let expected: Uuid =
            sqlx::query_scalar("select id from quote where outcome is null order by id limit 1")
                .fetch_one(&mut observer)
                .await
                .unwrap();
        let ev = events(&logs.text());
        assert_eq!(
            ev.iter()
                .filter(|e| e["event"] == "sweep_failed" && e["quote_id"] == expected.to_string())
                .count(),
            1
        );
        if split {
            counts(&mut observer, 0, 2, 1).await;
            exec(&mut other, "commit").await;
        } else {
            counts(&mut observer, 0, 2, 0).await;
            assert_eq!(call().await.unwrap().status(), 204);
            counts(&mut observer, 0, 2, 1).await;
            exec(&mut c, "commit").await;
        }
    }
}

#[path = "../support/tls.rs"]
mod tls;

#[tokio::test]
async fn development_stop_joins_job_and_sweep_before_stopped() {
    for sweep in [false, true] {
        let (db, p, mut c) = lab(&[]).await;
        pending(&db, &p, &mut c).await;
        drop(p);
        if sweep {
            exec(&mut c, OLD).await;
            exec(&mut c, EXHAUSTED).await;
        }
        hold(&mut c, SESSION).await;
        let files = tls::Certificates::new();
        assert!(!files.root.der().is_empty());
        let path = std::path::Path::new(env!("CARGO_BIN_EXE_logicshades"))
            .with_file_name("examples/development");
        let mut cmd = std::process::Command::new(path);
        cmd.env_clear()
            .env("PRIVATE_LINK_KEY", "0".repeat(64))
            .env("TICK_SECRET", "a".repeat(64))
            .env("TLS_CERT_FILE", files.dir.join(tls::API))
            .env("TLS_KEY_FILE", files.dir.join(format!("{}.key", tls::API)));
        let mut dev = Process::new(start_program(cmd, &db.url("DATABASE_URL"), &[]));
        waiting(&mut c, 1).await;
        let port: u16 = dev.base.rsplit_once(':').unwrap().1.parse().unwrap();
        assert_eq!(
            files
                .client(port)
                .get(format!("https://{}:{port}/health", tls::API))
                .send()
                .await
                .unwrap()
                .status(),
            200
        );
        let before = Instant::now();
        assert!(
            std::process::Command::new("kill")
                .args(["-INT", &dev.child.0.id().to_string()])
                .status()
                .unwrap()
                .success()
        );
        loop {
            assert!(before.elapsed() < Duration::from_secs(5));
            if let Some(status) = dev.child.0.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            tokio::task::yield_now().await;
        }
        let lines = dev.collect_events();
        assert_eq!(lines.last().unwrap()["event"], "stopped");
        assert!(
            !lines
                .iter()
                .any(|e| e["event"] == "job_failed" || e["event"] == "sweep_failed")
        );
        exec(&mut c, "commit").await;
        counts(&mut c, 0, 1, 0).await;
        if !sweep {
            yes(
                &mut c,
                "select attempts=1 and claim_id is not null and status='pending' from job",
            )
            .await;
        }
    }
}
