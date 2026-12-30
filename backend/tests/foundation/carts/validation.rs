use super::*;

#[tokio::test]
async fn validation_order_and_quantities() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    invalid(
        put(&p, CART, "").json(&json!({"lines":[]})),
        "based_on_revision",
        "missing",
    )
    .await;
    invalid(
        put(&p, DETAILS, "").json(&json!({"details_version":-1})),
        "details_version",
        "invalid",
    )
    .await;
    let req = || put(&p, CART, &t);
    let raw = || req().header("content-type", "application/json");
    for v in ["{", "[]", "null"] {
        invalid(raw().body(v), "body", "unreadable").await
    }
    let bytes = cart(0, vec![]).to_string();
    for r in [
        req(),
        req().header("content-type", "text/plain"),
        raw().header("content-type", "application/json"),
    ] {
        invalid(r.body(bytes.clone()), "body", "unreadable").await;
    }
    for (v, f, why) in [
        (json!({}), "based_on_revision", "missing"),
        (
            json!({"based_on_revision":2147483648_i64}),
            "based_on_revision",
            "invalid",
        ),
        (json!({"based_on_revision":0}), "lines", "missing"),
        (
            json!({"based_on_revision":0,"lines":null}),
            "lines",
            "invalid",
        ),
        (cart(0, vec![json!(null)]), "lines[0]", "invalid"),
        (cart(0, vec![json!({})]), "lines[0].item_id", "missing"),
        (
            cart(0, vec![json!({"item_id":item(101)})]),
            "lines[0].quantity",
            "missing",
        ),
        (
            cart(0, vec![json!({"item_id":item(101),"quantity":1})]),
            "lines[0].option_ids",
            "missing",
        ),
        (
            cart(0, vec![line(101, 1, &[102, 102])]),
            "lines[0].option_ids[1]",
            "repeated",
        ),
        (
            cart(0, vec![line(101, 0, &[]), line(112, 10000, &[])]),
            "lines[1].quantity",
            "invalid",
        ),
        (cart(0, vec![line(112, 1, &[]); 51]), "lines", "too_many"),
    ] {
        invalid(req().json(&v), f, why).await
    }
    for v in [
        r#"{"lines":null,"based_on_revision":-1}"#,
        r#"{"based_on_revision":-1,"lines":null}"#,
    ] {
        invalid(raw().body(v), "based_on_revision", "invalid").await;
    }
    let input = cart(0, vec![line(112, 1234, &[])]).to_string();
    for q in [
        "10000",
        "0",
        "-1",
        "-0",
        "2.0",
        "1e2",
        "99999999999999999999",
        r#""2""#,
        "null",
        "false",
        "1e999",
        &"9".repeat(400),
    ] {
        let (f, why) = if q.len() == 400 || q == "1e999" {
            ("body", "unreadable")
        } else if matches!(q, "0" | "-1") {
            ("lines[0].quantity", "below_one")
        } else {
            ("lines[0].quantity", "invalid")
        };
        invalid(raw().body(input.replace("1234", q)), f, why).await;
    }
    counts(&mut c, 0).await;
    for (rev, q) in [(0, 1), (1, 50), (2, 51), (3, 9999)] {
        let v = ok(req()
            .header("content-type", "Application/JSON; charset=utf-8")
            .body(cart(rev, vec![line(112, q, &[])]).to_string()))
        .await;
        assert_eq!(v["quote"]["lines"][0]["quantity"], q);
        assert_eq!(
            v["quote"]["total_cents"],
            match q {
                1 => 150,
                50 => 7500,
                51 => 7650,
                _ => 1499850,
            }
        );
        if q > 50 {
            assert_eq!(v["problems"][0]["kind"], "quantity")
        } else {
            assert_eq!(v["problems"], json!([]))
        }
    }
    assert!(!p.finish().iter().any(|v| v["event"] == "request_failed"));
}

#[tokio::test]
async fn limits_and_arithmetic_rollback() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    let before = used(&mut c).await;
    invalid(
        put(&p, CART, &t).json(&one(0, 999)),
        "lines[0].item_id",
        "unknown",
    )
    .await;
    assert_eq!(used(&mut c).await, before);
    exec(
        &mut c,
        "update menu_item set base_price_cents=9223372036854775807 where name='Dal Tadka'",
    )
    .await;
    check(
        put(&p, CART, &t).json(&cart(0, vec![line(107, 2, &[])])),
        500,
        true,
    )
    .await;
    assert_eq!(used(&mut c).await, before);
    counts(&mut c, 0).await;
    exec(
        &mut c,
        "update menu_item set base_price_cents=100000000 where name='Dal Tadka'",
    )
    .await;
    exec(
        &mut c,
        "update location set tax_rate_thousandths=100000 where public_code='all-hours'",
    )
    .await;
    let v = ok(put(&p, CART, &t).json(&cart(0, vec![line(107, 9999, &[]); 50]))).await;
    assert_eq!(v["quote"]["lines"].as_array().unwrap().len(), 50);
    assert_eq!(v["quote"]["subtotal_cents"], 49_995_000_000_000_i64);
    assert_eq!(v["quote"]["tax_cents"], 49_995_000_000_000_i64);
    assert_eq!(v["quote"]["total_cents"], 99_990_000_000_000_i64);
    assert_eq!(v["quote"], ok(get_session(&p, &t)).await["quote"]);
    let (token, _) = start(&p, "closed-cafe", "").await;
    let send = |ids: &[i32]| {
        put_at(&p, "closed-cafe", CART, &token).json(&cart(0, vec![line(301, 9999, ids); 50]))
    };
    let v = ok(send(&[301, 302, 303, 304, 305, 306])).await;
    assert_eq!(v["outcome"], "priced");
    assert_eq!(v["quote"]["lines"].as_array().unwrap().len(), 50);
    let stored_before = stored(&mut c).await;
    invalid(
        send(&[301, 302, 303, 304, 305, 306, 307]),
        "body",
        "too_large",
    )
    .await;
    assert_eq!(stored_before, stored(&mut c).await);
    let log = p.finish();
    let failures: Vec<_> = log
        .iter()
        .filter(|v| v["event"] == "request_failed")
        .collect();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0]["kind"], "status");
    assert_eq!(failures[0]["detail"], "500");
}

#[tokio::test]
async fn cart_settings() {
    let (db, p, _) = setup(&[("CART_LINE_MAX_QUANTITY", "1"), ("CART_MAX_LINES", "1")]).await;
    let (t, _) = start(&p, ALL, "").await;
    let v = ok(put(&p, CART, &t).json(&cart(0, vec![line(112, 2, &[])]))).await;
    assert_eq!(v["problems"][0]["kind"], "quantity");
    invalid(
        put(&p, CART, &t).json(&cart(1, vec![line(112, 1, &[]); 2])),
        "lines",
        "too_many",
    )
    .await;
    for (setting, val) in [
        ("CART_MAX_LINES", "51"),
        ("CART_MAX_LINES", "0"),
        ("CART_LINE_MAX_QUANTITY", "1001"),
        ("CART_LINE_MAX_QUANTITY", "0"),
    ] {
        let result = binary()
            .env("APP_ENV", "local")
            .env("DATABASE_URL", db.url("DATABASE_URL"))
            .env("PORT", p.base.rsplit_once(':').unwrap().1)
            .env(setting, val)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert_eq!(
            result.stderr,
            format!("Missing or invalid setting: {setting}\n").as_bytes()
        );
    }
}

#[tokio::test]
async fn canonical_identifiers() {
    let (db, p, mut c) = setup(&[]).await;
    db.fixture("INSERT INTO menu_item (id,restaurant_id,location_id,menu_category_id,name,other_spoken_names,description,display_order,base_price_cents,is_taxable,is_staff_needed,dietary_labels,sold_out_state,is_archived)
 SELECT 'abcdefab-1234-1234-1234-123456789abc',restaurant_id,location_id,menu_category_id,'Fixture','{}','',900,499,true,false,'{}','available',false FROM menu_item WHERE name='Idli';
 INSERT INTO item_modifier_group(restaurant_id,location_id,menu_item_id,modifier_group_id,is_size,display_order)
 SELECT restaurant_id,location_id,'abcdefab-1234-1234-1234-123456789abc',modifier_group_id,is_size,display_order FROM item_modifier_group WHERE menu_item_id='01900000-0000-7000-8003-000000000101';
 INSERT INTO modifier_option(id,restaurant_id,location_id,modifier_group_id,name,price_added_cents,display_order,is_archived)
 SELECT 'abcdefab-1234-1234-1234-123456789def',restaurant_id,location_id,modifier_group_id,'Test',50,9,false FROM modifier_option WHERE name='Tomato'").await;
    let (t, _) = start(&p, ALL, "").await;
    let id = "abcdefab-1234-1234-1234-123456789abc";
    let option = "abcdefab-1234-1234-1234-123456789def";
    let input = cart(
        0,
        vec![json!({"item_id":id,"option_ids":[option],"quantity":1})],
    );
    let v = ok(put(&p, CART, &t).json(&input)).await;
    assert_eq!(v["quote"]["lines"][0]["line_total_cents"], 549);
    let last = used(&mut c).await;
    for (s, f) in [(id, "lines[0].item_id"), (option, "lines[0].option_ids[0]")] {
        for bad in [
            s.to_uppercase(),
            s.replace('-', ""),
            format!("{{{s}}}"),
            format!("urn:uuid:{s}"),
            format!(" {s}"),
            format!("{s} "),
        ] {
            invalid(
                put(&p, CART, &t)
                    .header("content-type", "application/json")
                    .body(input.to_string().replace(s, &bad)),
                f,
                "invalid",
            )
            .await;
        }
    }
    assert_eq!(used(&mut c).await, last);
    counts(&mut c, 1).await;
}
