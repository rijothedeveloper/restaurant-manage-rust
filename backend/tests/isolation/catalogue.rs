use super::*;
use sqlx::Row;

#[tokio::test]
async fn every_table_and_policy() {
    let copy = CopyDb::new();
    let mut c = copy.app().await;
    let tables = sqlx::query(
        "SELECT relname,relowner::regrole::text AS owner,relrowsecurity,relforcerowsecurity
        FROM pg_class WHERE relnamespace='public'::regnamespace AND relkind IN ('r','p','f')",
    )
    .fetch_all(&mut c)
    .await
    .unwrap();
    let mut names = vec![];
    for row in &tables {
        let name: &str = row.get("relname");
        names.push(name);
        assert_eq!(row.get::<&str, _>("owner"), "ls_migrate", "{name}");
        // Platform administrators and dbmate versions belong to no tenant.
        let protected = !matches!(name, "admin_account" | "schema_migrations");
        assert_eq!(row.get::<bool, _>("relrowsecurity"), protected, "{name}");
        assert!(!row.get::<bool, _>("relforcerowsecurity"));
        let policies = sqlx::query(
            "SELECT permissive, roles::text AS roles,cmd,qual,with_check FROM pg_policies
            WHERE schemaname='public' AND tablename=$1 ORDER BY roles::text",
        )
        .bind(name)
        .fetch_all(&mut c)
        .await
        .unwrap();
        let resolver = matches!(name, "restaurant" | "location" | "job" | "quote");
        assert_eq!(
            policies.len(),
            usize::from(protected) + usize::from(resolver),
            "{name}"
        );
        if protected {
            let column = if name == "restaurant" {
                "id"
            } else {
                "restaurant_id"
            };
            let condition = format!("({column} = current_restaurant())");
            let p = &policies[0];
            assert_eq!(p.get::<&str, _>("roles"), "{ls_app}");
            assert_eq!(p.get::<&str, _>("permissive"), "PERMISSIVE");
            assert_eq!(p.get::<&str, _>("cmd"), "ALL");
            assert_eq!(p.get::<Option<&str>, _>("qual"), Some(condition.as_str()));
            assert_eq!(
                p.get::<Option<&str>, _>("with_check"),
                Some(condition.as_str())
            );
        }
        if resolver {
            let p = &policies[1];
            assert_eq!(p.get::<&str, _>("roles"), "{ls_resolver}");
            assert_eq!(p.get::<&str, _>("permissive"), "PERMISSIVE");
            assert_eq!(p.get::<&str, _>("cmd"), "SELECT");
            assert_eq!(p.get::<Option<&str>, _>("qual"), Some("true"));
            assert!(p.get::<Option<&str>, _>("with_check").is_none());
        }
    }
    for name in [
        "restaurant",
        "location",
        "job",
        "ordering_session",
        "quote",
        "quote_line",
        "location_ordering_state",
        "customer_order",
        "order_line",
        "order_event",
        "owner_account",
        "admin_account",
        "schema_migrations",
        "menu_category",
        "menu_item",
        "modifier_group",
        "modifier_option",
        "item_modifier_group",
        "service_period",
    ] {
        assert!(names.contains(&name));
    }
    for (table, definition) in [
        ("quote", "UNIQUE (restaurant_id, location_id, id)"),
        ("quote", "UNIQUE (ordering_session_id, revision)"),
        (
            "location_ordering_state",
            "UNIQUE (restaurant_id, location_id)",
        ),
        ("customer_order", "UNIQUE (quote_id)"),
        ("customer_order", "UNIQUE (restaurant_id, location_id, id)"),
        (
            "customer_order",
            "UNIQUE (restaurant_id, location_id, business_date, order_number)",
        ),
        ("order_line", r#"UNIQUE (order_id, "position")"#),
        ("order_event", "UNIQUE (order_id, order_version)"),
        ("quote_line", "UNIQUE (quote_id, \"position\")"),
        ("ordering_session", "UNIQUE (credential_hash)"),
        (
            "ordering_session",
            "UNIQUE (restaurant_id, location_id, id)",
        ),
        ("location", "UNIQUE (restaurant_id, id)"),
        ("owner_account", "UNIQUE (restaurant_id, id)"),
        ("menu_category", "UNIQUE (restaurant_id, location_id, id)"),
        ("menu_item", "UNIQUE (restaurant_id, location_id, id)"),
        ("modifier_group", "UNIQUE (restaurant_id, location_id, id)"),
        (
            "modifier_group",
            "UNIQUE (restaurant_id, location_id, id, is_size)",
        ),
        (
            "item_modifier_group",
            "UNIQUE (restaurant_id, location_id, menu_item_id, modifier_group_id)",
        ),
        (
            "service_period",
            "UNIQUE (restaurant_id, location_id, weekday, opens_minute)",
        ),
    ] {
        let unique: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT FROM pg_constraint
            WHERE conrelid=$1::text::regclass AND contype='u'
            AND pg_get_constraintdef(oid)=$2)",
        )
        .bind(table)
        .bind(definition)
        .fetch_one(&mut c)
        .await
        .unwrap();
        assert!(unique);
    }
}

#[tokio::test]
async fn roles_and_effective_privileges() {
    let copy = CopyDb::new();
    let mut c = copy.app().await;
    let roles: bool = sqlx::query_scalar("SELECT NOT (rolcanlogin OR rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole)
        AND has_schema_privilege(oid,'public','USAGE') AND NOT has_schema_privilege(oid,'public','CREATE')
        AND NOT has_database_privilege(oid,current_database(),'CREATE,TEMP')
        AND NOT EXISTS(SELECT FROM pg_auth_members WHERE member IN ('ls_app'::regrole,'ls_resolver'::regrole))
        FROM pg_roles WHERE rolname='ls_resolver'").fetch_one(&mut c).await.unwrap();
    assert!(roles);
    let members: Vec<(String, bool, bool, bool)> = sqlx::query_as(
        "SELECT member::regrole::text,set_option,inherit_option,admin_option
        FROM pg_auth_members WHERE roleid='ls_resolver'::regrole",
    )
    .fetch_all(&mut c)
    .await
    .unwrap();
    assert_eq!(members, [("ls_migrate".into(), true, false, false)]);
    let grants = sqlx::query("SELECT relname,attname,
        has_table_privilege('ls_app',t.oid,'SELECT') AS app_table,
        has_table_privilege('ls_resolver',t.oid,'SELECT') AS resolver_table,
        has_column_privilege('ls_app',t.oid,a.attnum,'SELECT') AS app_col,
        has_column_privilege('ls_resolver',t.oid,a.attnum,'SELECT') AS resolver_col,
        has_table_privilege('ls_app',t.oid,'INSERT') AS app_insert,
        has_column_privilege('ls_app',t.oid,a.attnum,'UPDATE') AS app_update,
        EXISTS (SELECT FROM unnest(ARRAY['ls_app','ls_resolver']) AS r
            WHERE CASE WHEN relname IN ('ordering_session','quote','quote_line','job','location_ordering_state','customer_order','order_line','order_event') AND r='ls_app' THEN
                has_table_privilege(r::name,t.oid,
                    'UPDATE,DELETE,TRUNCATE,REFERENCES,TRIGGER,MAINTAIN,SELECT WITH GRANT OPTION,INSERT WITH GRANT OPTION')
                OR has_column_privilege(r::name,t.oid,a.attnum,
                    'REFERENCES,SELECT WITH GRANT OPTION,INSERT WITH GRANT OPTION,UPDATE WITH GRANT OPTION')
            ELSE has_table_privilege(r::name,t.oid,
                'INSERT,UPDATE,DELETE,TRUNCATE,REFERENCES,TRIGGER,MAINTAIN,SELECT WITH GRANT OPTION')
               OR has_column_privilege(r::name,t.oid,a.attnum,'INSERT,UPDATE,REFERENCES,SELECT WITH GRANT OPTION') END) AS extra,
        EXISTS (SELECT FROM aclexplode(t.relacl) WHERE grantee=0)
          OR EXISTS (SELECT FROM aclexplode(a.attacl) WHERE grantee=0) AS public_access
        FROM pg_class t LEFT JOIN pg_attribute a ON a.attrelid=t.oid AND a.attnum>0 AND NOT a.attisdropped
        WHERE relnamespace='public'::regnamespace AND relkind IN ('r','p','f')")
        .fetch_all(&mut c).await.unwrap();
    assert!(!grants.is_empty());
    for row in grants {
        let name: &str = row.get("relname");
        let col: Option<&str> = row.get("attname");
        let app = matches!(
            name,
            "restaurant"
                | "location"
                | "job"
                | "ordering_session"
                | "quote"
                | "quote_line"
                | "location_ordering_state"
                | "customer_order"
                | "order_line"
                | "order_event"
                | "schema_migrations"
                | "menu_category"
                | "menu_item"
                | "modifier_group"
                | "modifier_option"
                | "item_modifier_group"
                | "service_period"
        );
        assert_eq!(row.get::<bool, _>("app_table"), app, "{name}");
        assert!(!row.get::<bool, _>("resolver_table"));
        if matches!(
            name,
            "job"
                | "ordering_session"
                | "quote"
                | "quote_line"
                | "location_ordering_state"
                | "customer_order"
                | "order_line"
                | "order_event"
        ) {
            assert!(row.get::<bool, _>("app_insert"));
            assert_eq!(
                row.get::<bool, _>("app_update"),
                match name {
                    "ordering_session" => matches!(
                        col,
                        Some(
                            "last_used_at"
                                | "pickup_name"
                                | "contact_number"
                                | "allergy_answer"
                                | "allergy_answered_at"
                                | "wants_texts"
                                | "wants_texts_at"
                                | "details_version"
                        )
                    ),
                    "job" => matches!(
                        col,
                        Some(
                            "due_at"
                                | "status"
                                | "attempts"
                                | "claim_id"
                                | "claim_expires_at"
                                | "error_note"
                                | "updated_at"
                        )
                    ),
                    "quote" => matches!(
                        col,
                        Some(
                            "status"
                                | "outcome"
                                | "outcome_reason"
                                | "decided_at"
                                | "decided_contact_number"
                                | "first_confirmed_at"
                                | "confirmed_details_version"
                                | "confirmed_contact_number"
                        )
                    ),
                    "customer_order" => col == Some("version"),
                    "location_ordering_state" => matches!(
                        col,
                        Some("order_counter_date" | "order_counter" | "change_counter")
                    ),
                    _ => false,
                }
            );
        }
        assert!(!row.get::<bool, _>("extra"), "{name} {col:?}");
        assert!(!row.get::<bool, _>("public_access"));
        if let Some(col) = col {
            let resolver = match name {
                "quote" => matches!(
                    col,
                    "id" | "restaurant_id" | "location_id" | "status" | "first_confirmed_at"
                ),
                "job" => matches!(
                    col,
                    "id" | "restaurant_id" | "kind" | "due_at" | "status" | "claim_expires_at"
                ),
                "restaurant" => matches!(col, "id" | "status"),
                "location" => matches!(col, "id" | "restaurant_id" | "public_code" | "status"),
                _ => false,
            };
            assert_eq!(row.get::<bool, _>("app_col"), app);
            assert_eq!(row.get::<bool, _>("resolver_col"), resolver, "{name}.{col}");
        }
    }
}

#[tokio::test]
async fn function_allowlist() {
    let copy = CopyDb::new();
    let mut c = copy.app().await;
    let functions = sqlx::query(
        "SELECT oid::regprocedure::text AS signature,proowner::regrole::text AS owner,
        pg_get_function_result(oid) AS result,
        prosecdef,provolatile::text AS volatility,proconfig,
        ARRAY(SELECT grantee::regrole::text FROM aclexplode(proacl) ORDER BY 1) AS grantees,
        EXISTS(SELECT FROM aclexplode(proacl) WHERE is_grantable) AS can_grant
        FROM pg_proc WHERE pronamespace='public'::regnamespace ORDER BY signature",
    )
    .fetch_all(&mut c)
    .await
    .unwrap();
    let expected = [
        (
            "active_locations()",
            "TABLE(location_id uuid, restaurant_id uuid)",
        ),
        ("current_restaurant()", "uuid"),
        (
            "due_jobs(text[])",
            "TABLE(job_id uuid, restaurant_id uuid, kind text)",
        ),
        ("keep_public_code()", "trigger"),
        (
            "location_by_code(text)",
            "TABLE(location_id uuid, restaurant_id uuid, active boolean)",
        ),
        (
            "overdue_confirmations(interval,uuid)",
            "TABLE(quote_id uuid, restaurant_id uuid, location_id uuid)",
        ),
    ];
    assert_eq!(functions.len(), expected.len());
    for (row, (name, result)) in functions.iter().zip(expected) {
        assert_eq!(row.get::<&str, _>("signature"), name);
        assert_eq!(row.get::<&str, _>("result"), result, "{name}");
        let lookup = matches!(
            name,
            "active_locations()"
                | "due_jobs(text[])"
                | "location_by_code(text)"
                | "overdue_confirmations(interval,uuid)"
        );
        let trigger = name == "keep_public_code()";
        assert_eq!(
            row.get::<&str, _>("owner"),
            if lookup { "ls_resolver" } else { "ls_migrate" }
        );
        assert_eq!(row.get::<bool, _>("prosecdef"), lookup);
        assert_eq!(
            row.get::<&str, _>("volatility"),
            if trigger { "v" } else { "s" }
        );
        assert_eq!(
            row.get::<Vec<String>, _>("proconfig"),
            [if lookup {
                "search_path=pg_catalog, public"
            } else {
                "search_path=pg_catalog"
            }]
        );
        let allowed: &[&str] = if lookup {
            &["ls_app"]
        } else if trigger {
            &["ls_migrate"]
        } else {
            &["ls_app", "ls_migrate"]
        };
        assert_eq!(row.get::<Vec<String>, _>("grantees"), allowed);
        assert!(!row.get::<bool, _>("can_grant"));
    }
}
