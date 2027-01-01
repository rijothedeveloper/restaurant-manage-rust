use super::*;

#[tokio::test]
async fn revision_history() {
    let (_db, p, mut c) = setup(&[]).await;
    let (token, _) = start(&p, ALL, "").await;
    let a = vec![line(101, 2, &[102]), line(112, 1, &[])];
    let first = json!({
        "outcome":"priced",
        "quote":{
            "revision":1,
            "lines":[
                {"item_id":item(101),"name":"Idli","quantity":2,"options":["Tomato"],"option_ids":[option(102)],
                 "line_total_cents":1098,"line_total_text":"$10.98"},
                {"item_id":item(112),"name":"Bottled Water","quantity":1,"options":[],"option_ids":[],
                 "line_total_cents":150,"line_total_text":"$1.50"}
            ],
            "subtotal_cents":1248,"subtotal_text":"$12.48",
            "tax_cents":103,"tax_text":"$1.03",
            "total_cents":1351,"total_text":"$13.51","pickup_estimate_minutes":15
        },
        "problems":[]
    });
    let mut frozen = String::new();
    // Replacement changes only revision 4's status, checked separately below.
    let history = "select json_build_array(
        (select json_agg(to_jsonb(q) - 'status' order by revision) from quote q where revision<=4),
        (select json_agg(l order by l.id) from quote_line l join quote q on q.id=l.quote_id
         where q.revision<=4))::text";
    for (step, (base, id, rev, total)) in [
        (0, 0, 1, 1351),
        (1, 0, 1, 1351),
        (0, 0, 1, 1351),
        (1, 0, 2, 1351),
        (2, 105, 3, 1093),
        (3, 107, 4, 1093),
        (3, 105, 4, 1093),
        (2, 107, 4, 1093),
        (4, 107, 5, 1202),
        (4, 107, 5, 1202),
        (4, 107, 5, 1202),
        (5, 107, 6, 1202),
        (6, 107, 6, 1202),
        (6, 107, 7, 1202),
        (7, 112, 8, 150),
        (8, 112, 9, 150),
        (8, 112, 9, 150),
    ]
    .into_iter()
    .enumerate()
    {
        let step = step + 1;
        match step {
            9 => {
                exec(
                    &mut c,
                    "update menu_item set base_price_cents=1099 where name='Dal Tadka'",
                )
                .await
            }
            11 => {
                exec(
                    &mut c,
                    "update menu_item set sold_out_state='until_restored' where name='Dal Tadka'",
                )
                .await
            }
            14 => {
                exec(
                    &mut c,
                    "update location set preparation_minutes=25 where public_code='all-hours'",
                )
                .await
            }
            16 => {
                exec(
                    &mut c,
                    "update location set tax_rate_thousandths=10000 where public_code='all-hours'",
                )
                .await
            }
            _ => {}
        }
        let input = match step {
            1..=3 => cart(base, a.clone()),
            4 => cart(base, a.iter().rev().cloned().collect()),
            _ => one(base, id),
        };
        let before = stored(&mut c).await;
        let last = used(&mut c).await;
        let v = ok(put(&p, CART, &token).json(&input)).await;
        assert!(used(&mut c).await > last);
        let stale = matches!(step, 7 | 11);
        assert_eq!(v["outcome"], if stale { "stale" } else { "priced" });
        assert_eq!(v["quote"]["revision"], rev);
        assert_eq!(v["quote"]["total_cents"], total);
        assert_eq!(
            v["quote"]["tax_cents"],
            match rev {
                3 | 4 => 94,
                8 | 9 => 0,
                _ => 103,
            }
        );
        assert_eq!(
            v["quote"]["pickup_estimate_minutes"],
            if step < 14 { 15 } else { 25 }
        );
        if step <= 3 {
            assert_eq!(v, first)
        }
        if stale {
            assert_eq!(before, stored(&mut c).await)
        }
        if step == 1 {
            assert!(scalar::<bool>(&mut c,"select taxable_subtotal_cents=1098 and tax_rate_thousandths=9375 and tax_method='subtotal_half_up' from quote").await)
        }
        if step == 8 {
            assert!(
                scalar::<bool>(
                    &mut c,
                    "select bool_and((status='current') = (revision=4)) from quote"
                )
                .await
            );
            frozen = scalar(&mut c, history).await;
        }
        if step >= 9 {
            assert_eq!(
                frozen,
                scalar::<String>(&mut c, history).await,
                "historical quote or line changed at step {step}"
            );
            assert!(
                scalar::<bool>(
                    &mut c,
                    "select bool_and(status='superseded') from quote where revision<=4"
                )
                .await
            );
        }
        if step == 11 {
            let read = ok(get_session(&p, &token)).await;
            assert_eq!(read["quote"], v["quote"]);
            assert_eq!(read["problems"], json!([]));
        }
        if (12..=14).contains(&step) {
            assert_eq!(v["problems"][0]["kind"], "sold_out");
            assert!(
                !v["problems"][0]["alternatives"]
                    .as_array()
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(v["quote"]["lines"][0]["name"], "Dal Tadka");
        } else {
            assert_eq!(v["problems"], json!([]))
        }
        counts(&mut c, rev).await;
    }
    assert_eq!(
        scalar::<i32>(
            &mut c,
            "select tax_rate_thousandths from quote where status='current'"
        )
        .await,
        10000
    );
}

#[tokio::test]
async fn stored_problems_survive_menu_changes() {
    let (_db, p, mut c) = setup(&[]).await;
    let (token, _) = start(&p, ALL, "").await;
    exec(
        &mut c,
        "update menu_item set sold_out_state='until_restored' where name='Dal Tadka'",
    )
    .await;
    let priced = ok(put(&p, CART, &token).json(&one(0, 107))).await;
    assert_eq!(priced["outcome"], "priced");
    assert_eq!(priced["quote"]["revision"], 1);
    assert_eq!(priced["problems"][0]["kind"], "sold_out");
    assert!(
        !priced["problems"][0]["alternatives"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let before = stored(&mut c).await;
    exec(
        &mut c,
        "update menu_item set sold_out_state='available', base_price_cents=1099 where name='Dal Tadka'",
    )
    .await;
    let read = ok(get_session(&p, &token)).await;
    let resume = ok(trusted(request(Method::POST, url(&p, ALL) + "s", &token))).await;
    let stale = ok(put(&p, CART, &token).json(&one(0, 107))).await;
    assert_eq!(stale["outcome"], "stale");
    for (path, response) in [("C7", read), ("C3", resume), ("stale C4", stale)] {
        assert_eq!(response["quote"], priced["quote"], "{path} quote");
        assert_eq!(response["problems"], priced["problems"], "{path} problems");
    }
    assert_eq!(stored(&mut c).await, before);
}

#[tokio::test]
async fn seeded_quotes() {
    let (_db, p, mut c) = setup(&[]).await;
    for (code, lines, sub, tax, total, minutes, rate, problem) in [
        (
            "night-owl",
            vec![line(201, 1, &[202]), line(203, 1, &[])],
            1748,
            144,
            1892,
            20,
            8250,
            None,
        ),
        (
            "closed-cafe",
            vec![line(301, 1, &[314, 304])],
            899,
            72,
            971,
            10,
            8000,
            Some("choice_required"),
        ),
        (
            ALL,
            vec![line(111, 1, &[])],
            249,
            23,
            272,
            15,
            9375,
            Some("needs_staff"),
        ),
        (ALL, vec![], 0, 0, 0, 15, 9375, None),
    ] {
        let (token, _) = start(&p, code, "").await;
        let v = ok(put_at(&p, code, CART, &token).json(&cart(0, lines.clone()))).await;
        let q = &v["quote"];
        assert_eq!(q["lines"].as_array().unwrap().len(), lines.len());
        assert_eq!(q["subtotal_cents"], sub);
        assert_eq!(q["tax_cents"], tax);
        assert_eq!(q["total_cents"], total);
        assert_eq!(q["pickup_estimate_minutes"], minutes);
        let expected=problem.map(|kind|json!([{"kind":kind,"line":0,"group_id":(kind=="choice_required").then_some("01900000-0000-7000-8004-000000000301"),"option_id":null,"alternatives":[]}])).unwrap_or(json!([]));
        assert_eq!(v["problems"], expected);
        assert_eq!(
            scalar::<i32>(
                &mut c,
                "select tax_rate_thousandths from quote order by created_at desc limit 1"
            )
            .await,
            rate
        );
        if code == "closed-cafe" {
            let retry =
                ok(put_at(&p, code, CART, &token).json(&cart(1, vec![line(301, 1, &[304, 314])])))
                    .await;
            assert_eq!(v, retry);
        }
    }
}

#[tokio::test]
async fn availability_changes_preserve_old_snapshots() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    let send = |base| put(&p, CART, &t).json(&cart(base, vec![line(101, 1, &[102])]));
    let original = ok(send(0)).await;
    assert_eq!(original["problems"], json!([]));
    exec(
        &mut c,
        "UPDATE modifier_option SET is_archived=true WHERE name='Tomato'",
    )
    .await;
    let changed = ok(send(1)).await;
    assert_eq!(changed["quote"]["revision"], 2);
    assert_eq!(changed["problems"][0]["kind"], "option_unavailable");
    assert_eq!(changed["problems"][0]["option_id"], option(102));
    exec(
        &mut c,
        "UPDATE menu_item SET is_archived=true WHERE name='Idli'",
    )
    .await;
    let archived = ok(send(2)).await;
    assert_eq!(archived["quote"]["revision"], 3);
    assert_eq!(archived["problems"][0]["kind"], "unavailable");
    assert_eq!(archived["quote"]["lines"], original["quote"]["lines"]);
    assert_eq!(ok(send(2)).await, archived);
    counts(&mut c, 3).await;
}
