use logicshades::config::Config;
#[path = "support/copy.rs"]
mod copy;
use copy::CopyDb;
#[path = "support/seed.rs"]
mod seed;
use seed::*;
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

#[path = "isolation/catalogue.rs"]
mod catalogue;
#[path = "isolation/writes.rs"]
mod writes;

async fn owner(db: &CopyDb) -> PgConnection {
    PgConnection::connect(&db.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap()
}

fn refused(e: sqlx::Error, code: &str) {
    assert_eq!(
        e.as_database_error().unwrap().code().as_deref(),
        Some(code),
        "{e}"
    );
}

async fn context(c: &mut PgConnection, value: &str) {
    sqlx::query("SELECT set_config('app.restaurant_id',$1,true)")
        .bind(value)
        .execute(c)
        .await
        .unwrap();
}

#[tokio::test]
async fn scoped_reads_and_device_location() {
    use logicshades::{
        db::{Database, MIGRATIONS},
        restaurants,
    };
    let copy = seeded().await;
    let db = Database::new(&copy.config(), MIGRATIONS);
    for (tenant, device, expected) in [
        (A, None, vec![MAIN, ANNEX]),
        (A, Some(MAIN), vec![MAIN]),
        (B, None, vec![OWL]),
        (B, Some(MAIN), vec![]),
    ] {
        let mut tx = db.begin(tenant, device).await.unwrap();
        assert_eq!(tx.location_id(), device);
        assert_eq!(
            restaurants::restaurant(&mut tx).await.unwrap().unwrap().id,
            tenant
        );
        let rows = restaurants::locations(&mut tx).await.unwrap();
        assert!(rows.iter().all(|l| l.restaurant_id == tenant));
        assert_eq!(rows.iter().map(|l| l.id).collect::<Vec<_>>(), expected);
        tx.commit().await.unwrap();
    }
}

#[tokio::test]
async fn exact_lookup_and_active_list_inside_and_outside_context() {
    use logicshades::db::{Database, MIGRATIONS, ResolvedLocation};
    let copy = seeded().await;
    let db = Database::new(&copy.config(), MIGRATIONS);
    for (code, id, active) in [("all-hours", MAIN, true), ("annex", ANNEX, false)] {
        assert_eq!(
            db.location_by_code(code).await.unwrap(),
            Some(ResolvedLocation {
                location_id: id,
                restaurant_id: A,
                active
            })
        );
    }
    for code in ["ALL-HOURS", "unknown", "all-%", "all-hours "] {
        assert_eq!(db.location_by_code(code).await.unwrap(), None);
    }
    assert_eq!(db.active_locations().await.unwrap().len(), 3);
    copy.fixture("UPDATE restaurant SET status='suspended' WHERE name='Closed Cafe'")
        .await;
    let mut active = db
        .active_locations()
        .await
        .unwrap()
        .into_iter()
        .map(|l| (l.location_id, l.restaurant_id))
        .collect::<Vec<_>>();
    active.sort();
    assert_eq!(active, [(MAIN, A), (OWL, B)]);
    let mut c = copy.app().await;
    for scoped in [false, true] {
        let mut tx = c.begin().await.unwrap();
        if scoped {
            context(&mut tx, &A.to_string()).await;
        }
        let found: Vec<(Uuid, Uuid, bool)> =
            sqlx::query_as("SELECT * FROM location_by_code('night-owl')")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(found, [(OWL, B, true)]);
        let ids: Vec<(Uuid, Uuid)> = sqlx::query_as("SELECT * FROM active_locations() ORDER BY 1")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        assert_eq!(ids, active);
        let direct: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM location ORDER BY id")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        assert_eq!(direct, if scoped { vec![MAIN, ANNEX] } else { vec![] });
        tx.commit().await.unwrap();
    }
}

#[tokio::test]
async fn composite_reference_rejects_other_restaurant() {
    let copy = seeded().await;
    copy.fixture(
        "CREATE TABLE reference_fixture(restaurant_id uuid,location_id uuid,
        FOREIGN KEY(restaurant_id,location_id) REFERENCES location(restaurant_id,id));
        GRANT INSERT ON reference_fixture TO ls_app",
    )
    .await;
    let mut c = copy.app().await;
    for id in [OWL, MAIN] {
        let mut tx = c.begin().await.unwrap();
        context(&mut tx, &A.to_string()).await;
        let result = sqlx::query("INSERT INTO reference_fixture VALUES($1,$2)")
            .bind(A)
            .bind(id)
            .execute(&mut *tx)
            .await;
        if id == OWL {
            refused(result.unwrap_err(), "23503");
            tx.rollback().await.unwrap();
        } else {
            assert_eq!(result.unwrap().rows_affected(), 1);
            tx.commit().await.unwrap();
        }
    }
}

#[tokio::test]
async fn location_guard_and_permanent_codes() {
    let copy = seeded().await;
    let mut c = owner(&copy).await;
    let insert =
        "INSERT INTO location(restaurant_id,name,address,time_zone,contact_number,public_code,
        tax_rate_thousandths,tax_method,preparation_minutes,automatic_acceptance_limit_cents,status)
        VALUES($1,'Test','Test','UTC','test',$2,0,'subtotal_half_up',0,0,$3)";
    for code in [
        "ab",
        &"x".repeat(41),
        "A-b",
        "a.b",
        "a_b",
        "-ab",
        "ab-",
        "aéb",
    ] {
        refused(
            sqlx::query(insert)
                .bind(A)
                .bind(code)
                .bind("inactive")
                .execute(&mut c)
                .await
                .unwrap_err(),
            "23514",
        );
    }
    for tenant in [A, B] {
        refused(
            sqlx::query(insert)
                .bind(tenant)
                .bind("all-hours")
                .bind("inactive")
                .execute(&mut c)
                .await
                .unwrap_err(),
            "23505",
        );
    }
    refused(
        sqlx::query(insert)
            .bind(A)
            .bind("a-1")
            .bind("active")
            .execute(&mut c)
            .await
            .unwrap_err(),
        "23505",
    );
    for code in ["a-1", &"x".repeat(40)] {
        sqlx::query(insert)
            .bind(A)
            .bind(code)
            .bind("inactive")
            .execute(&mut c)
            .await
            .unwrap();
    }
    refused(
        sqlx::query("UPDATE location SET status='active' WHERE id=$1")
            .bind(ANNEX)
            .execute(&mut c)
            .await
            .unwrap_err(),
        "23505",
    );
    refused(
        sqlx::query("UPDATE location SET public_code='new-code' WHERE id=$1")
            .bind(MAIN)
            .execute(&mut c)
            .await
            .unwrap_err(),
        "23514",
    );
}

#[tokio::test]
async fn allowed_statuses_on_all_four_tables() {
    let copy = seeded().await;
    copy.fixture(
        "INSERT INTO owner_account(restaurant_id,name,email,status)
         SELECT id,'Demo','owner@example.invalid','active' FROM restaurant WHERE name='All Hours';
         INSERT INTO admin_account(name,email,status) VALUES('Demo','admin@example.invalid','active')",
    ).await;
    let mut c = owner(&copy).await;
    let cases: [(&str, &[&str]); 4] = [
        (
            "UPDATE restaurant SET status=$1 WHERE name='All Hours'",
            &["active", "suspended", "offboarded"],
        ),
        (
            "UPDATE location SET status=$1 WHERE public_code='all-hours'",
            &["inactive", "active"],
        ),
        (
            "UPDATE owner_account SET status=$1",
            &["active", "disabled"],
        ),
        (
            "UPDATE admin_account SET status=$1",
            &["active", "disabled"],
        ),
    ];
    for (sql, allowed) in cases {
        refused(
            sqlx::query(sql)
                .bind("unknown")
                .execute(&mut c)
                .await
                .unwrap_err(),
            "23514",
        );
        for status in allowed {
            let result = sqlx::query(sql)
                .bind(*status)
                .execute(&mut c)
                .await
                .unwrap();
            assert_eq!(result.rows_affected(), 1);
        }
    }
}

#[tokio::test]
async fn location_amounts_duration_and_tax_method() {
    let copy = seeded().await;
    let mut c = owner(&copy).await;
    let sql = "UPDATE location SET tax_rate_thousandths=$1, preparation_minutes=$2,
        automatic_acceptance_limit_cents=$3, tax_method=$4 WHERE id=$5";
    for (rate, minutes, cents, method) in [
        (-1, 0, 0_i64, "subtotal_half_up"),
        (0, -1, 0, "subtotal_half_up"),
        (0, 0, -1, "subtotal_half_up"),
        (0, 0, 0, "unknown"),
        (0, 0, 0, "subtotal_half_up"),
    ] {
        let result = sqlx::query(sql)
            .bind(rate)
            .bind(minutes)
            .bind(cents)
            .bind(method)
            .bind(MAIN)
            .execute(&mut c)
            .await;
        if (rate, minutes, cents, method) == (0, 0, 0, "subtotal_half_up") {
            assert_eq!(result.unwrap().rows_affected(), 1);
        } else {
            refused(result.unwrap_err(), "23514");
        }
    }
}

#[tokio::test]
async fn logicshades_numbers_are_optional_nonempty_and_globally_unique() {
    let copy = seeded().await;
    let mut c = owner(&copy).await;
    let number = Some("+12025550199");
    for (location, value, error) in [
        (MAIN, None, None),
        (OWL, None, None),
        (MAIN, Some(""), Some("23514")),
        (MAIN, number, None),
        (OWL, number, Some("23505")),
        (OWL, Some("+12025550198"), None),
    ] {
        let result = sqlx::query("UPDATE location SET logicshades_number=$1 WHERE id=$2")
            .bind(value)
            .bind(location)
            .execute(&mut c)
            .await;
        if let Some(code) = error {
            refused(result.unwrap_err(), code);
        } else {
            assert_eq!(result.unwrap().rows_affected(), 1);
        }
    }
}

#[tokio::test]
async fn lowercase_unique_accounts() {
    let copy = seeded().await;
    let mut c = owner(&copy).await;
    for sql in [
        "INSERT INTO owner_account(name,email,status,restaurant_id) VALUES('Demo',$1,'active',$2)",
        "INSERT INTO admin_account(name,email,status) SELECT 'Demo',$1,'active' WHERE $2::uuid IS NOT NULL",
    ] {
        for (email, id, err) in [
            ("Demo@example.invalid", A, Some("23514")),
            ("demo@example.invalid", A, None),
            ("demo@example.invalid", B, Some("23505")),
        ] {
            let r = sqlx::query(sql).bind(email).bind(id).execute(&mut c).await;
            if let Some(code) = err {
                refused(r.unwrap_err(), code)
            } else {
                assert_eq!(r.unwrap().rows_affected(), 1)
            }
        }
    }
}

#[tokio::test]
async fn metadata_read_only_and_accounts_private() {
    let copy = seeded().await;
    let mut c = copy.app().await;
    let versions: Vec<String> =
        sqlx::query_scalar("SELECT version FROM schema_migrations ORDER BY version")
            .fetch_all(&mut c)
            .await
            .unwrap();
    assert_eq!(versions, logicshades::db::MIGRATIONS);
    for sql in [
        "INSERT INTO schema_migrations VALUES('9')",
        "UPDATE schema_migrations SET version='9'",
        "DELETE FROM schema_migrations",
        "SELECT * FROM owner_account",
        "SELECT * FROM admin_account",
        "INSERT INTO admin_account DEFAULT VALUES",
        "UPDATE admin_account SET name='test'",
        "DELETE FROM admin_account",
    ] {
        refused(sqlx::query(sql).execute(&mut c).await.unwrap_err(), "42501");
    }
}
