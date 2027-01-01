use super::{PathValue, get};
use crate::{
    db::{Database, DbFailure, RestaurantTx},
    menu,
    restaurants::{self, Location, Restaurant},
};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use serde_json::{Value, json};

pub(super) const TRACKING: &str = "/api/v1/o/{code}/tracking";
pub(super) fn routes(cfg: &crate::config::Config) -> Router<Database> {
    let links = crate::ordering::Links::new(cfg);
    Router::new()
        .route(
            TRACKING,
            get(move |db, code, request| tracking(db, code, request, links)),
        )
        .route("/api/v1/o/{code}", get(profile))
        .route("/api/v1/o/{code}/menu", get(menu_page))
}

async fn tracking(
    State(db): State<Database>,
    PathValue(code): PathValue,
    request: axum::extract::Request,
    links: crate::ordering::Links,
) -> Result<Response, DbFailure> {
    let missing = || StatusCode::NOT_FOUND.into_response();
    if !valid(&code) {
        return Ok(missing());
    }
    let Some(id) = links.verify(
        request
            .headers()
            .get_all("x-ls-link")
            .iter()
            .map(|h| h.as_bytes()),
    ) else {
        return Ok(missing());
    };
    let Some(ids) = db.location_by_code(&code).await?.filter(|l| l.active) else {
        return Ok(missing());
    };
    let mut tx = db.begin(ids.restaurant_id, Some(ids.location_id)).await?;
    let result = links.read(&mut tx, id).await?;
    tx.commit().await?;
    Ok(result.map_or_else(missing, |body| Json(body).into_response()))
}

async fn profile(
    State(db): State<Database>,
    PathValue(code): PathValue,
) -> Result<Response, DbFailure> {
    serve(db, code, false).await
}

async fn menu_page(
    State(db): State<Database>,
    PathValue(code): PathValue,
) -> Result<Response, DbFailure> {
    serve(db, code, true).await
}

pub(super) fn valid(code: &str) -> bool {
    (3..=40).contains(&code.len())
        && !code.starts_with('-')
        && !code.ends_with('-')
        && code
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

async fn serve(db: Database, code: String, show_menu: bool) -> Result<Response, DbFailure> {
    if !valid(&code) {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let Some(ids) = db.location_by_code(&code).await?.filter(|l| l.active) else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let mut tx = db.begin(ids.restaurant_id, Some(ids.location_id)).await?;
    let Some(restaurant) = restaurants::restaurant(&mut tx)
        .await?
        .filter(|r| r.status == "active")
    else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let Some(location) = restaurants::locations(&mut tx)
        .await?
        .pop()
        .filter(|l| l.status == "active")
    else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let at = sqlx::query_scalar!(r#"SELECT clock_timestamp() AS "now!""#)
        .fetch_one(tx.connection())
        .await?;
    let answer = if show_menu {
        build_menu(&mut tx, &location, at).await?
    } else {
        build_profile(&mut tx, &restaurant, &location, at).await?
    };
    tx.commit().await?;
    Ok(Json(answer).into_response())
}

pub(crate) fn instant(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub async fn build_profile(
    tx: &mut RestaurantTx,
    r: &Restaurant,
    l: &Location,
    at: DateTime<Utc>,
) -> Result<Value, sqlx::Error> {
    let h = menu::hours(tx, at, &l.time_zone).await?;
    let state = menu::availability(&h.occurrences, at, h.local_date);
    let next = if state.can_order {
        None
    } else {
        state.next_start.map(instant)
    };
    Ok(json!({
        "restaurant":{"name":r.name},
        "location":{"code":l.public_code,"name":l.name,"address":l.address,
            "contact_number":l.contact_number,"time_zone":l.time_zone,"preparation_minutes":l.preparation_minutes},
        "hours":h.periods,"is_business_open":state.is_open,
        "ordering":{"is_available":state.can_order,"reason":state.reason(),"next_opening_at":next},
        "payment_options":["pay_at_pickup"],"notices":[],"as_of":instant(at)
    }))
}

pub async fn build_menu(
    tx: &mut RestaurantTx,
    l: &Location,
    at: DateTime<Utc>,
) -> Result<Value, sqlx::Error> {
    let h = menu::hours(tx, at, &l.time_zone).await?;
    let day = menu::availability(&h.occurrences, at, h.local_date).business_day;
    let categories = menu::whole_menu(tx).await?;
    Ok(json!({"categories":visible(&categories,day),"as_of":instant(at)}))
}

pub fn money(cents: i64, addition: bool) -> String {
    let sign = if addition { "+" } else { "" };
    format!("{sign}${}.{:02}", cents / 100, cents % 100)
}

fn visible(categories: &[menu::Category], day: NaiveDate) -> Vec<Value> {
    categories
        .iter()
        .filter_map(|c| {
            let items: Vec<_> = c
                .items
                .iter()
                .filter_map(|i| public_item(c, i, day))
                .collect();
            (!items.is_empty()).then(|| json!({"id":c.id.to_string(),"name":c.name,"items":items}))
        })
        .collect()
}

fn public_item(category: &menu::Category, i: &menu::Item, day: NaiveDate) -> Option<Value> {
    if !menu::orderable(category, i) {
        return None;
    }
    let mut cheapest: Option<i64> = None;
    let mut groups = Vec::new();
    for g in &i.groups {
        let mut options = Vec::new();
        for o in g.options.iter().filter(|o| !o.is_archived) {
            let price = if g.is_size {
                let full = o.size_price_cents?;
                cheapest = Some(cheapest.map_or(full, |old| old.min(full)));
                full
            } else {
                o.price_added_cents
            };
            options.push(json!({"id":o.id.to_string(),"name":o.name,"price_cents":price,"price_text":money(price,!g.is_size)}));
        }
        if options.is_empty() {
            continue;
        }
        groups.push(
            json!({"id":g.id.to_string(),"name":g.name,"is_size":g.is_size,
            "min_options":g.min_options,"max_options":g.max_options,"options":options}),
        );
    }
    let price = cheapest.unwrap_or(i.base_price_cents);
    Some(
        json!({"id":i.id.to_string(),"name":i.name,"description":i.description,
        "price_cents":price,"price_text":money(price,false),"has_sizes":cheapest.is_some(),
        "is_sold_out":menu::sold_out(&i.sold_out_state,i.sold_out_business_date,day),
        "dietary_labels":i.dietary_labels,"modifier_groups":groups}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn cents_and_codes() {
        for (amount, text) in [(0, "$0.00"), (1, "$0.01"), (125000, "$1250.00")] {
            assert_eq!(money(amount, false), text);
            assert_eq!(money(amount, true), format!("+{text}"));
        }
        for code in ["abc", "0--a", &"x".repeat(40)] {
            assert!(valid(code));
        }
        for code in [
            "ab",
            "-abc",
            "abc-",
            "aBc",
            "éa",
            "a.b",
            "a\0b",
            &"a".repeat(41),
        ] {
            assert!(!valid(code));
        }
    }

    #[test]
    fn only_satisfiable_groups() {
        let choice = |archived| menu::Choice {
            id: Uuid::now_v7(),
            name: "Choice".into(),
            price_added_cents: 10,
            size_price_cents: None,
            is_archived: archived,
        };
        let item = |name: &str, min_options, options: Vec<menu::Choice>| menu::Item {
            id: Uuid::now_v7(),
            name: name.into(),
            description: String::new(),
            base_price_cents: 100,
            is_taxable: true,
            is_staff_needed: false,
            other_spoken_names: vec![],
            dietary_labels: vec![],
            sold_out_state: "available".into(),
            sold_out_business_date: None,
            is_archived: false,
            groups: vec![menu::Group {
                id: Uuid::now_v7(),
                name: "Extras".into(),
                min_options,
                max_options: 2,
                is_size: false,
                options,
            }],
        };
        let mut plain = item("Plain", 0, vec![]);
        plain.groups.clear();
        let mut size = item("No sizes", 1, vec![choice(true)]);
        size.groups[0].is_size = true;
        size.groups[0].max_options = 1;
        let c = menu::Category {
            id: Uuid::now_v7(),
            name: "Test".into(),
            is_archived: false,
            items: vec![
                plain,
                size,
                item("Empty", 1, vec![choice(true)]),
                item("Too few", 2, vec![choice(false), choice(true)]),
                item("Exactly", 2, vec![choice(false), choice(false)]),
                item("Optional", 0, vec![choice(true)]),
            ],
        };
        let result = visible(&[c], NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        let shown = result[0]["items"].as_array().unwrap();
        assert_eq!(
            shown
                .iter()
                .map(|i| i["name"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["Plain", "Exactly", "Optional"]
        );
        assert_eq!(
            shown[1]["modifier_groups"][0]["options"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(shown[2]["modifier_groups"], json!([]));
    }
}
