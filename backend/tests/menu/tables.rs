use super::*;
use sqlx::AssertSqlSafe;

// Dynamic SQL here consists only of the fixed test identifiers and literal cases below.

const TABLES: [&str; 6] = [
    "menu_category",
    "menu_item",
    "modifier_group",
    "modifier_option",
    "item_modifier_group",
    "service_period",
];

async fn refused(c: &mut PgConnection, sql: &str, code: &str) {
    let e = sqlx::query(AssertSqlSafe(sql.to_owned()))
        .execute(c)
        .await
        .unwrap_err();
    assert_eq!(
        e.as_database_error().unwrap().code().as_deref(),
        Some(code),
        "{sql}"
    );
}

async fn accepted(c: &mut PgConnection, sql: &str) {
    assert_eq!(
        sqlx::query(AssertSqlSafe(sql.to_owned()))
            .execute(c)
            .await
            .unwrap()
            .rows_affected(),
        1,
        "{sql}"
    );
}

#[tokio::test]
async fn checks_and_boundaries() {
    let copy = with_menu().await;
    let mut c = owner(&copy).await;
    for (table, filter, valid, invalid) in [
        (
            "menu_item",
            "name='Idli'",
            "base_price_cents=0",
            vec!["base_price_cents=-1"],
        ),
        (
            "modifier_option",
            "name='Coconut'",
            "price_added_cents=0",
            vec!["price_added_cents=-1"],
        ),
        (
            "menu_item",
            "name='Idli'",
            "sold_out_state='business_day',sold_out_business_date='2027-01-01'",
            vec![
                "sold_out_state='unknown',sold_out_business_date=NULL",
                "sold_out_business_date=NULL",
                "sold_out_state='available'",
                "sold_out_state='until_restored'",
            ],
        ),
        (
            "modifier_group",
            "name='Chutney'",
            "min_options=0,max_options=1",
            vec!["min_options=-1", "max_options=0", "min_options=2"],
        ),
        (
            "modifier_group",
            "name='Portion'",
            "min_options=1,max_options=1",
            vec!["min_options=0", "max_options=2"],
        ),
        (
            "service_period",
            "id='01900000-0000-7000-8007-000000000401'",
            "weekday=7,opens_minute=1,closes_minute=1441,ordering_starts_minute=1,ordering_stops_minute=1441",
            vec![
                "weekday=0",
                "weekday=8",
                "opens_minute=-1,closes_minute=1400,ordering_stops_minute=1400",
                "opens_minute=1440,ordering_starts_minute=1440",
                "closes_minute=1",
                "closes_minute=1442",
                "ordering_starts_minute=0",
                "ordering_stops_minute=1442",
                "ordering_starts_minute=1441",
            ],
        ),
    ] {
        let update = |set: &str| format!("UPDATE {table} SET {set} WHERE {filter}");
        accepted(&mut c, &update(valid)).await;
        for wrong in invalid {
            refused(&mut c, &update(wrong), "23514").await;
        }
    }
}

fn key(kind: i32, n: i32) -> String {
    format!("'01900000-0000-7000-800{kind}-{n:012}'")
}

#[tokio::test]
async fn uniqueness_and_size_references() {
    let copy = with_menu().await;
    let mut c = owner(&copy).await;
    let link = |item, g, size| {
        format!(
            "INSERT INTO item_modifier_group(restaurant_id,location_id,menu_item_id,modifier_group_id,is_size,display_order) VALUES({},{},{},{},{size},1)",
            key(0, 3),
            key(1, 4),
            key(3, item),
            key(4, g)
        )
    };
    refused(&mut c, &link(302, 302, true), "23503").await;
    accepted(&mut c, &link(302, 302, false)).await;
    refused(&mut c, &link(302, 302, false), "23505").await;
    refused(&mut c, &link(302, 301, false), "23503").await;
    accepted(&mut c, &link(302, 301, true)).await;
    refused(&mut c, &link(302, 304, true), "23505").await;
    refused(
        &mut c,
        &format!(
            "UPDATE modifier_group SET is_size=false WHERE id={}",
            key(4, 301)
        ),
        "23503",
    )
    .await;
    let period = format!(
        "INSERT INTO service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute) VALUES({},{},1,0,120,0,120)",
        key(0, 3),
        key(1, 4)
    );
    accepted(&mut c, &period).await;
    refused(&mut c, &period, "23505").await;
}

#[tokio::test]
async fn composite_links_respect_both_scopes() {
    let copy = with_menu().await;
    let mut c = owner(&copy).await;
    // All target groups below are ordinary groups, so only scope can reject them.
    for (table, k, col, parent, other) in [
        ("menu_item", 3, "menu_category_id", 2, 201),
        ("modifier_option", 5, "modifier_group_id", 4, 202),
        ("item_modifier_group", 6, "menu_item_id", 3, 201),
        ("item_modifier_group", 6, "modifier_group_id", 4, 202),
    ] {
        let update = |n| {
            format!(
                "UPDATE {table} SET {col}={} WHERE id={}",
                key(parent, n),
                key(k, 101)
            )
        };
        accepted(&mut c, &update(101)).await;
        for n in [401, other] {
            refused(&mut c, &update(n), "23503").await;
        }
    }
    for (table, k) in TABLES.iter().zip(2..=7) {
        let update = |n| {
            format!(
                "UPDATE {table} SET location_id={} WHERE id={}",
                key(1, n),
                key(k, 101)
            )
        };
        accepted(&mut c, &update(1)).await;
        refused(&mut c, &update(3), "23503").await;
        let fk:bool=sqlx::query_scalar("SELECT EXISTS(SELECT FROM pg_constraint WHERE conrelid=$1::text::regclass AND confrelid='location'::regclass AND pg_get_constraintdef(oid)='FOREIGN KEY (restaurant_id, location_id) REFERENCES location(restaurant_id, id)')")
            .bind(*table).fetch_one(&mut c).await.unwrap();
        assert!(fk, "{table}");
    }
}

#[tokio::test]
async fn read_only_and_tenant_scoped() {
    let copy = with_menu().await;
    let mut c = copy.app().await;
    for table in TABLES {
        let read = format!("SELECT DISTINCT restaurant_id FROM {table}");
        let empty = sqlx::query_scalar::<_, Uuid>(AssertSqlSafe(read.clone()))
            .fetch_all(&mut c)
            .await
            .unwrap();
        assert!(empty.is_empty());
        for n in [1, 2] {
            let mut tx = c.begin().await.unwrap();
            let tenant = Uuid::parse_str(key(0, n).trim_matches('\'')).unwrap();
            sqlx::query("SELECT set_config('app.restaurant_id',$1,true)")
                .bind(tenant.to_string())
                .execute(&mut *tx)
                .await
                .unwrap();
            let ids = sqlx::query_scalar::<_, Uuid>(AssertSqlSafe(read.clone()))
                .fetch_all(&mut *tx)
                .await
                .unwrap();
            assert_eq!(ids, [tenant]);
            tx.rollback().await.unwrap();
        }
        for stmt in [
            format!("INSERT INTO {table} SELECT * FROM {table} WHERE false"),
            format!("UPDATE {table} SET updated_at=now() WHERE false"),
            format!("DELETE FROM {table} WHERE false"),
        ] {
            refused(&mut c, &stmt, "42501").await;
        }
    }
}
