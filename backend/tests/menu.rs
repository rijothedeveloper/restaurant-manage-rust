use chrono::{DateTime, Utc};
use logicshades::{
    config::Config,
    db::{Database, MIGRATIONS, RestaurantTx},
    http::ordering::*,
    menu::*,
    restaurants,
};
use serde_json::Value;
use sqlx::{Connection, PgConnection};
use uuid::Uuid;
#[path = "support/copy.rs"]
mod copy;
use copy::CopyDb;
#[path = "support/menu.rs"]
mod fixtures;
use fixtures::*;
#[path = "menu/pricing.rs"]
mod pricing;
#[path = "menu/tables.rs"]
mod tables;
#[path = "menu/time.rs"]
mod time;

async fn owner(copy: &CopyDb) -> PgConnection {
    PgConnection::connect(&copy.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap()
}

async fn transaction(copy: &CopyDb, code: &str) -> RestaurantTx {
    let db = Database::new(&copy.config(), MIGRATIONS);
    let ids = db.location_by_code(code).await.unwrap().unwrap();
    db.begin(ids.restaurant_id, Some(ids.location_id))
        .await
        .unwrap()
}

#[tokio::test]
async fn exact_contract_examples() {
    let copy = with_menu().await;
    let cases: Vec<Value> = serde_json::from_str(include_str!("support/examples.json")).unwrap();
    assert_eq!(cases.len(), 5);
    for (i, case) in cases.iter().enumerate() {
        let code = case["location"]["code"].as_str().unwrap_or("closed-cafe");
        let mut tx = transaction(&copy, code).await;
        let loc = restaurants::locations(&mut tx)
            .await
            .unwrap()
            .pop()
            .unwrap();
        let restaurant = restaurants::restaurant(&mut tx).await.unwrap().unwrap();
        let at = case["as_of"].as_str().unwrap().parse().unwrap();
        let answer = if i == 4 {
            assert_eq!(loc.id, CAFE);
            build_menu(&mut tx, &loc, at).await
        } else {
            build_profile(&mut tx, &restaurant, &loc, at).await
        }
        .unwrap();
        assert_eq!(answer, *case, "example {}", i + 1);
    }
}

#[tokio::test]
async fn whole_menu_retains_omissions_and_prices_once() {
    let copy = with_menu().await;
    let mut tx = transaction(&copy, "closed-cafe").await;
    let categories = whole_menu(&mut tx).await.unwrap();
    assert_eq!(categories.len(), 4);
    assert!(categories[3].is_archived && !categories[3].items[0].is_archived);
    assert!(categories[2].items[0].is_archived);
    let items = &categories[0].items;
    assert_eq!(items.len(), 5);
    assert_eq!(items[0].other_spoken_names, ["masala dosai"]);
    assert!(items[0].groups[0].options[2].is_archived && items[2].is_archived);
    for i in [&items[3], &items[4], &categories[1].items[1]] {
        assert!(!i.is_archived);
        assert!(
            !i.groups[0].options.is_empty() && i.groups[0].options.iter().all(|o| o.is_archived)
        );
    }
    for (item, names, total) in [
        (
            &items[0],
            vec!["Large", "Paneer", "Hot", "Extra sambar", "Ghee"],
            1524,
        ),
        (&items[0], vec!["Regular", "Potato", "Mild"], 899),
        (&items[0], vec!["Regular", "Paneer", "Mild"], 1049),
        (&categories[1].items[0], vec!["Large"], 549),
        (&items[1], vec![], 749),
    ] {
        let mut stored = item.base_price_cents;
        let mut base = item.base_price_cents;
        let mut additions = 0;
        for name in names {
            let o = item
                .groups
                .iter()
                .flat_map(|g| &g.options)
                .find(|o| o.name == name)
                .unwrap();
            stored += o.price_added_cents;
            if let Some(full) = o.size_price_cents {
                base = full;
            } else {
                additions += o.price_added_cents;
            }
        }
        assert_eq!(stored, total);
        assert_eq!(base + additions, total);
        assert_ne!(899 + 1199, total);
    }
}

#[tokio::test]
async fn each_menu_read_is_location_scoped() {
    // Assembly can discard another location's rows by parent ID. Make one
    // Annex name at a time fail decoding before assembly, in a private copy.
    // The link query reads the name from its joined modifier group.
    for fixture in [
        "ALTER TABLE modifier_option ALTER COLUMN name DROP NOT NULL;
         UPDATE modifier_option SET name = NULL WHERE name = 'Stew'",
        "ALTER TABLE modifier_group ALTER COLUMN name DROP NOT NULL;
         UPDATE modifier_group SET name = NULL WHERE name = 'Side'",
        "ALTER TABLE menu_item ALTER COLUMN name DROP NOT NULL;
         UPDATE menu_item SET name = NULL WHERE name = 'Appam'",
    ] {
        let copy = with_menu().await;
        copy.fixture(fixture).await;
        let mut main = transaction(&copy, "all-hours").await;
        let mut annex = transaction(&copy, "annex").await;
        assert!(matches!(
            whole_menu(&mut annex).await,
            Err(sqlx::Error::ColumnDecode { source, .. })
                if source.is::<sqlx::error::UnexpectedNullError>()
        ));
        assert_eq!(whole_menu(&mut main).await.unwrap().len(), 3);
    }
}

#[tokio::test]
async fn prices_and_location_scope() {
    let copy = with_menu().await;
    let at = "2026-12-23T20:15:00Z".parse().unwrap();
    for (code, nitems, periods) in [
        ("all-hours", 12, 7),
        ("annex", 1, 1),
        ("night-owl", 3, 8),
        ("closed-cafe", 9, 0),
    ] {
        let mut tx = transaction(&copy, code).await;
        let l = restaurants::locations(&mut tx)
            .await
            .unwrap()
            .pop()
            .unwrap();
        let r = restaurants::restaurant(&mut tx).await.unwrap().unwrap();
        let full = whole_menu(&mut tx).await.unwrap();
        let items: Vec<_> = full.iter().flat_map(|c| &c.items).collect();
        assert_eq!(items.len(), nitems);
        let h = hours(&mut tx, at, &l.time_zone).await.unwrap();
        assert_eq!(h.periods.len(), periods);
        let profile = build_profile(&mut tx, &r, &l, at).await.unwrap();
        assert_eq!(profile["hours"].as_array().unwrap().len(), periods);
        let page = build_menu(&mut tx, &l, at).await.unwrap();
        if code == "all-hours" {
            assert!(
                items
                    .iter()
                    .any(|i| i.is_staff_needed && i.name == "Wedding Tea")
            );
            assert!(
                items
                    .iter()
                    .any(|i| !i.is_taxable && i.name == "Bottled Water")
            );
            assert_eq!(items[0].other_spoken_names, ["idly"]);
            assert_eq!(items[0].groups[0].id, items[1].groups[0].id);
            assert!(
                h.periods
                    .iter()
                    .all(|p| p.opens_minute == 0 && p.closes_minute == 1440)
            );
            assert!(!page.to_string().contains("000000000401"));
            assert_eq!(page["categories"].as_array().unwrap().len(), 3);
        }
        if code == "annex" {
            assert_eq!(full.len(), 1);
            assert_eq!(items[0].name, "Appam");
            assert_eq!(items[0].groups[0].options[0].name, "Stew");
            assert_eq!(h.periods[0].opens_minute, 600);
            assert_eq!(h.occurrences.len(), 2);
            assert_eq!(
                h.occurrences[0].opens,
                "2026-12-28T18:00:00Z".parse::<DateTime<Utc>>().unwrap()
            );
        }
        let shown: Vec<_> = page["categories"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|c| c["items"].as_array().unwrap())
            .collect();
        assert_eq!(shown.len(), if code == "closed-cafe" { 4 } else { nitems });
        let mut visible_sizes = Vec::new();
        for public in shown {
            let i = items
                .iter()
                .find(|i| public["id"] == i.id.to_string())
                .unwrap();
            let mut sizes = vec![];
            for g in public["modifier_groups"].as_array().unwrap() {
                let group = i
                    .groups
                    .iter()
                    .find(|x| g["id"] == x.id.to_string())
                    .unwrap();
                assert_eq!(g["is_size"], group.is_size);
                for o in g["options"].as_array().unwrap() {
                    let choice = group
                        .options
                        .iter()
                        .find(|x| o["id"] == x.id.to_string())
                        .unwrap();
                    let mut amount = choice.price_added_cents;
                    if group.is_size {
                        amount += i.base_price_cents;
                        sizes.push(amount);
                        assert_eq!(o["name"], choice.name);
                        visible_sizes.push((i.name.as_str(), choice.name.as_str(), amount));
                        assert_eq!(choice.size_price_cents, Some(amount));
                    }
                    assert_eq!(o["price_cents"], amount);
                    assert_eq!(o["price_text"], money(amount, !group.is_size));
                }
            }
            assert_eq!(public["has_sizes"], !sizes.is_empty());
            assert_eq!(
                public["price_cents"],
                sizes.iter().min().copied().unwrap_or(i.base_price_cents)
            );
        }
        // A missing size (or whole group) would otherwise skip its price checks.
        let expected: &[(&str, &str, i64)] = match code {
            "night-owl" => &[
                ("Vegetable Biryani", "Regular", 1099),
                ("Vegetable Biryani", "Large", 1399),
            ],
            "closed-cafe" => &[
                ("Masala Dosa", "Regular", 899),
                ("Masala Dosa", "Large", 1199),
                ("Mango Lassi", "Small", 399),
                ("Mango Lassi", "Large", 549),
            ],
            _ => &[],
        };
        assert_eq!(visible_sizes, expected, "{code} sizes");
    }
}

#[tokio::test]
async fn seed_is_repeatable_and_restores_sold_out() {
    let db = CopyDb::new();
    let run = || {
        let program = std::path::Path::new(env!("CARGO_BIN_EXE_logicshades"))
            .with_file_name("examples")
            .join("seed");
        let result = std::process::Command::new(program)
            .env_clear()
            .env("MIGRATION_DATABASE_URL", db.url("MIGRATION_DATABASE_URL"))
            .output()
            .unwrap();
        assert!(result.status.success() && result.stderr.is_empty());
        String::from_utf8(result.stdout).unwrap()
    };
    assert_eq!(run(), "Seeded 105 rows.\n");
    assert_eq!(run(), "Seed unchanged.\n");
    db.fixture("UPDATE menu_item SET sold_out_state='available' WHERE name='Plain Dosa'")
        .await;
    let mut tx = transaction(&db, "closed-cafe").await;
    assert_eq!(
        whole_menu(&mut tx).await.unwrap()[0].items[1].sold_out_state,
        "available"
    );
    tx.commit().await.unwrap();
    assert_eq!(run(), "Seeded 1 rows.\n");
    let mut tx = transaction(&db, "closed-cafe").await;
    assert_eq!(
        whole_menu(&mut tx).await.unwrap()[0].items[1].sold_out_state,
        "until_restored"
    );
    assert_eq!(run(), "Seed unchanged.\n");
}
