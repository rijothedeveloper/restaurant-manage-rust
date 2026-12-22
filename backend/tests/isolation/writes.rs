use super::*;
use sqlx::AssertSqlSafe;
use uuid::uuid;

// A separate restaurant without dependants allows the successful delete and
// key-change controls to run without a foreign key masking the policy result.
const FREE: Uuid = uuid!("01900000-0000-7000-8000-000000000004");
const NEW: Uuid = uuid!("01900000-0000-7000-8000-000000000005");

async fn snapshot(c: &mut PgConnection, table: &str) -> Vec<String> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT row_to_json(t)::text FROM {table} t ORDER BY id"
    )))
    .fetch_all(c)
    .await
    .unwrap()
}

#[tokio::test]
async fn writes_require_privilege_and_matching_context() {
    let copy = seeded().await;
    copy.fixture("INSERT INTO restaurant(id,name,status) VALUES ('01900000-0000-7000-8000-000000000004','Free','active');
        INSERT INTO owner_account(restaurant_id,name,email,status)
        SELECT id,name,id::text || '@example.invalid','active' FROM restaurant WHERE name <> 'Free'").await;
    let mut migration = owner(&copy).await;
    let mut app = copy.app().await;
    let cases = [
        ("restaurant","id",FREE,NEW,"INSERT INTO restaurant(id,name,status) VALUES($1,'New','active')"),
        ("location","restaurant_id",A,A,"INSERT INTO location(restaurant_id,name,address,time_zone,contact_number,public_code,
            tax_rate_thousandths,tax_method,preparation_minutes,automatic_acceptance_limit_cents,status)
            VALUES($1,'Test','Test','UTC','test','new-code',0,'subtotal_half_up',0,0,'inactive')"),
        ("owner_account","restaurant_id",A,A,"INSERT INTO owner_account(restaurant_id,name,email,status) VALUES($1,'Test','new@example.invalid','active')")
    ];
    for (table, key, tenant, insert_id, insert) in cases {
        let before = snapshot(&mut migration, table).await;
        let statements = [
            ("INSERT", insert.to_owned(), insert_id),
            (
                "UPDATE",
                format!("UPDATE {table} SET name='Edited' WHERE {key}=$1"),
                tenant,
            ),
            (
                "DELETE",
                format!("DELETE FROM {table} WHERE {key}=$1"),
                tenant,
            ),
        ];
        for (privilege, sql, target) in &statements {
            assert!(!has(&mut app, table, privilege).await);
            let mut tx = app.begin().await.unwrap();
            context(&mut tx, &target.to_string()).await;
            refused(
                sqlx::query(AssertSqlSafe(sql.clone()))
                    .bind(target)
                    .execute(&mut *tx)
                    .await
                    .unwrap_err(),
                "42501",
            );
            tx.rollback().await.unwrap();
        }
        // The WHERE clause and the read tests also need SELECT on owner_account.
        sqlx::query(AssertSqlSafe(format!(
            "GRANT SELECT,INSERT,UPDATE,DELETE ON {table} TO ls_app"
        )))
        .execute(&mut migration)
        .await
        .unwrap();
        let other = B.to_string();
        let own = tenant.to_string();
        for setting in [
            None,
            Some(""),
            Some("invalid"),
            Some(other.as_str()),
            Some(own.as_str()),
        ] {
            let mut fresh = copy.app().await;
            let mut tx = fresh.begin().await.unwrap();
            if let Some(value) = setting {
                context(&mut tx, value).await;
            }
            let rows =
                sqlx::query_scalar::<_, Uuid>(AssertSqlSafe(format!("SELECT {key} FROM {table}")))
                    .fetch_all(&mut *tx)
                    .await;
            match setting {
                Some("invalid") => refused(rows.unwrap_err(), "22P02"),
                None | Some("") => assert!(rows.unwrap().is_empty()),
                Some(id) => {
                    let rows = rows.unwrap();
                    assert_eq!(
                        rows.len(),
                        if table == "location" && id == A.to_string() {
                            2
                        } else {
                            1
                        }
                    );
                    assert!(rows.iter().all(|v| v.to_string() == id));
                }
            }
            tx.rollback().await.unwrap();
        }
        for (privilege, sql, target) in statements {
            let right = target.to_string();
            for setting in [
                None,
                Some(""),
                Some("invalid"),
                Some(other.as_str()),
                Some(right.as_str()),
            ] {
                let mut fresh = copy.app().await;
                let mut tx = fresh.begin().await.unwrap();
                if let Some(value) = setting {
                    context(&mut tx, value).await;
                }
                assert!(has(&mut tx, table, privilege).await);
                let result = sqlx::query(AssertSqlSafe(sql.clone()))
                    .bind(target)
                    .execute(&mut *tx)
                    .await;
                if setting == Some(right.as_str()) {
                    let count = if table == "location" && privilege != "INSERT" {
                        2
                    } else {
                        1
                    };
                    assert_eq!(result.unwrap().rows_affected(), count);
                    tx.rollback().await.unwrap();
                } else if setting == Some("invalid") {
                    refused(result.unwrap_err(), "22P02");
                    tx.rollback().await.unwrap();
                } else if privilege == "INSERT" {
                    refused(result.unwrap_err(), "42501");
                    tx.rollback().await.unwrap();
                } else {
                    assert_eq!(result.unwrap().rows_affected(), 0);
                    tx.commit().await.unwrap();
                }
                assert_eq!(snapshot(&mut migration, table).await, before);
            }
        }
        let dest = if table == "restaurant" { NEW } else { B };
        for to in [dest, tenant] {
            let mut tx = app.begin().await.unwrap();
            context(&mut tx, &tenant.to_string()).await;
            assert!(has(&mut tx, table, "UPDATE").await);
            let r = sqlx::query(AssertSqlSafe(format!(
                "UPDATE {table} SET {key}=$1 WHERE {key}=$2"
            )))
            .bind(to)
            .bind(tenant)
            .execute(&mut *tx)
            .await;
            if to == tenant {
                assert!(r.unwrap().rows_affected() > 0)
            } else {
                refused(r.unwrap_err(), "42501")
            }
            tx.rollback().await.unwrap();
            assert_eq!(snapshot(&mut migration, table).await, before);
        }
    }
}

async fn has(c: &mut PgConnection, table: &str, privilege: &str) -> bool {
    sqlx::query_scalar("SELECT has_table_privilege(current_user,$1,$2)")
        .bind(table)
        .bind(privilege)
        .fetch_one(c)
        .await
        .unwrap()
}
