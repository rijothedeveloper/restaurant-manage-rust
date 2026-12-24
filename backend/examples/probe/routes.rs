use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use logicshades::{
    db::{Database, DbFailure},
    http::{PathValue, get},
    restaurants,
};
use serde_json::json;
use std::{
    sync::{Condvar, Mutex},
    time::Duration,
};

pub const MARKER: &str = "panic-private-marker";

pub fn routes() -> Router<Database> {
    Router::new()
        .route("/probe/panic", get(panic_route))
        .route("/probe/panic/first", get(first))
        .route("/probe/panic/second", get(second))
        .route("/probe/panic/background", get(background))
        .route(
            "/probe/status/418",
            get(|| async { StatusCode::IM_A_TEAPOT }),
        )
        .route(
            "/probe/status/502",
            get(|| async { StatusCode::BAD_GATEWAY }),
        )
        .route(
            "/probe/status/500",
            get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
        )
        .route(
            "/probe/status/503",
            get(|| async { StatusCode::SERVICE_UNAVAILABLE }),
        )
        .route("/probe/{code}", get(lookup))
}

async fn lookup(
    State(db): State<Database>,
    PathValue(code): PathValue,
) -> Result<Response, DbFailure> {
    let Some(location) = db.location_by_code(&code).await?.filter(|l| l.active) else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let mut tx = db.begin(location.restaurant_id, None).await?;
    let restaurant = restaurants::restaurant(&mut tx).await?;
    tx.commit().await?;
    if restaurant.is_none() {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    Ok(Json(json!({"ok":true})).into_response())
}

async fn panic_route() {
    panic!("{MARKER}") // panic:single
}
async fn background() -> Json<serde_json::Value> {
    let result = tokio::spawn(async { panic!("{MARKER}") }).await;
    Json(json!({"panicked":result.is_err_and(|e|e.is_panic())}))
}

async fn first() {
    let _wait = Wait(false);
    panic!("{MARKER}") // panic:first
}
async fn second() {
    let _wait = Wait(true);
    panic!("{MARKER}") // panic:second
}

// Each pair runs in a fresh child. Both hooks must run before either task exits.
static PAIR: (Mutex<[bool; 2]>, Condvar) = (Mutex::new([false; 2]), Condvar::new());
struct Wait(bool);
impl Drop for Wait {
    fn drop(&mut self) {
        use std::io::Write;
        use tokio::runtime::{Handle, RuntimeFlavor};
        if !matches!(
            Handle::try_current().map(|h| h.runtime_flavor()),
            Ok(RuntimeFlavor::MultiThread)
        ) {
            return;
        }
        tokio::task::block_in_place(|| {
            let Ok(mut seen) = PAIR.0.lock() else { return };
            seen[usize::from(self.0)] = true;
            PAIR.1.notify_all();
            let other = usize::from(!self.0);
            let overlap = PAIR
                .1
                .wait_timeout_while(seen, Duration::from_secs(2), |s| !s[other])
                .is_ok_and(|(s, wait)| s[other] && !wait.timed_out());
            let name = if self.0 { "second" } else { "first" };
            let _ = writeln!(
                std::io::stdout().lock(),
                "{{\"cleanup\":\"{name}\",\"overlap\":{overlap}}}"
            );
        });
    }
}
