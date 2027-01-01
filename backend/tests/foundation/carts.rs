use super::*;
use reqwest::{RequestBuilder, header::HeaderMap};
use sqlx::{Connection, PgConnection};

const ORIGIN: &str = "http://127.0.0.1:5173";
const OTHER: &str = "http://127.0.0.1:5174";
const CART: &str = "/cart";
const DETAILS: &str = "/details";
const ALL: &str = "all-hours";
const PHONE: &str = "+14155552671";

async fn setup(settings: &[(&str, &str)]) -> (CopyDb, Process, PgConnection) {
    let db = populated().await;
    db.fixture(include_str!("../../../dev/menu.sql")).await;
    let mut cmd = binary();
    cmd.env("CORS_ALLOWED_ORIGINS", ORIGIN);
    cmd.env("CONFIRMATION_RESPONSE_BUDGET_MS", "60000");
    let p = Process::new(start_program(cmd, &db.url("DATABASE_URL"), settings));
    let c = PgConnection::connect(&db.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap();
    (db, p, c)
}
fn url(p: &Process, code: &str) -> String {
    format!("{}/api/v1/o/{code}/session", p.base)
}
fn request(method: Method, url: String, token: &str) -> RequestBuilder {
    let mut r = client().request(method, url);
    if !token.is_empty() {
        r = r.header("cookie", token)
    }
    r
}
fn trusted(r: RequestBuilder) -> RequestBuilder {
    r.header("origin", ORIGIN).header("x-ls-request", "1")
}
fn put_at(p: &Process, code: &str, path: &str, token: &str) -> RequestBuilder {
    trusted(request(Method::PUT, url(p, code) + path, token))
}
fn put(p: &Process, path: &str, token: &str) -> RequestBuilder {
    put_at(p, ALL, path, token)
}
fn get_session(p: &Process, token: &str) -> RequestBuilder {
    request(Method::GET, url(p, ALL), token).header("origin", ORIGIN)
}

async fn check(req: RequestBuilder, status: u16, allowed: bool) -> (HeaderMap, Value) {
    let res = req.send().await.unwrap();
    assert_eq!(res.status(), status);
    let h = res.headers().clone();
    assert_eq!(
        h.get("access-control-allow-origin").map(|v| v.as_bytes()),
        allowed.then_some(ORIGIN.as_bytes())
    );
    assert_eq!(
        h.get("access-control-allow-credentials")
            .map(|v| v.as_bytes()),
        allowed.then_some("true".as_bytes())
    );
    if status == 204 {
        assert!(!h.contains_key("cache-control"));
        assert!(res.bytes().await.unwrap().is_empty());
        return (h, Value::Null);
    }
    assert_eq!(h["cache-control"], "no-store");
    if status == 401 {
        assert_eq!(h["www-authenticate"], r#"LS-Session realm="ordering""#)
    } else if status != 201 {
        assert!(!h.contains_key("set-cookie"))
    }
    let text = res.text().await.unwrap();
    for marker in [
        PHONE,
        "4155552671",
        "415.555.2671",
        "(415) 555-2671",
        "inventedKey",
        "inventedValue",
    ] {
        assert!(!text.contains(marker))
    }
    let data: Value = serde_json::from_str(&text).unwrap();
    if status >= 400 {
        let code = match status {
            400 => "validation_failed",
            401 => "unauthorized",
            403 => "forbidden",
            404 => "not_found",
            429 => "rate_limited",
            500 => "internal",
            _ => panic!(),
        };
        assert_eq!(data["error"]["code"], code);
    }
    (h, data)
}
async fn ok(req: RequestBuilder) -> Value {
    check(req, 200, true).await.1
}
async fn invalid(req: RequestBuilder, field: &str, why: &str) {
    let err = check(req, 400, true).await.1;
    assert_eq!(
        err["error"]["fields"],
        json!([{"field":field,"problem":why}])
    );
}
fn empty() -> Value {
    json!({"details_version":0,"pickup_name":null,"contact_number_last_four":null,"allergy_answer":"not_answered","wants_texts":null})
}
async fn start(p: &Process, code: &str, old: &str) -> (String, Value) {
    let (h, v) = check(
        trusted(request(Method::POST, url(p, code) + "s", old)),
        201,
        true,
    )
    .await;
    assert!(
        v == json!({"session":{"expires_at":v["session"]["expires_at"]},"private_link":v["private_link"],"quote":null,"problems":[],"details":empty(),"notices":[],"pending_confirmation":null,"last_outcome":null})
    );
    (
        h["set-cookie"]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned(),
        v,
    )
}
fn item(i: i32) -> String {
    format!("01900000-0000-7000-8003-{i:012}")
}
fn option(i: i32) -> String {
    format!("01900000-0000-7000-8005-{i:012}")
}
fn line(id: i32, q: i64, opts: &[i32]) -> Value {
    json!({"item_id":item(id),"quantity":q,"option_ids":opts.iter().copied().map(option).collect::<Vec<_>>()})
}
fn cart(rev: i32, lines: Vec<Value>) -> Value {
    json!({"based_on_revision":rev,"lines":lines})
}
fn one(rev: i32, id: i32) -> Value {
    cart(rev, vec![line(id, 1, &[])])
}
async fn scalar<T>(c: &mut PgConnection, sql: &'static str) -> T
where
    T: Send + Unpin + for<'a> sqlx::Decode<'a, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    sqlx::query_scalar(sql).fetch_one(c).await.unwrap()
}
async fn exec(c: &mut PgConnection, sql: &'static str) {
    sqlx::query(sql).execute(c).await.unwrap();
}
async fn stored(c: &mut PgConnection) -> String {
    scalar(c,"select json_build_array((select json_agg(q order by revision) from quote q),(select json_agg(l order by id) from quote_line l))::text").await
}
async fn used(c: &mut PgConnection) -> chrono::DateTime<chrono::Utc> {
    scalar(c, "select last_used_at from ordering_session").await
}
async fn counts(c: &mut PgConnection, n: i64) {
    let result:(i64,i64,i64)=sqlx::query_as("select count(*),count(distinct revision),count(*) filter(where status='current') from quote").fetch_one(c).await.unwrap();
    assert_eq!(result, (n, n, n.min(1)));
}

async fn denied(c: &mut PgConnection, sql: &'static str, code: &str) {
    let err = sqlx::query(sql).execute(c).await.unwrap_err();
    assert_eq!(err.as_database_error().unwrap().code().unwrap(), code);
}

#[path = "carts/confirmation.rs"]
mod confirmation;
#[path = "carts/details.rs"]
mod details;
#[path = "carts/quotes.rs"]
mod quotes;
#[path = "carts/security.rs"]
mod security;
#[path = "carts/transactions.rs"]
mod transactions;
#[path = "carts/validation.rs"]
mod validation;

#[path = "carts/tracking.rs"]
mod tracking;
