use super::*;

#[tokio::test]
async fn detail_versions_consent_and_expiry() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, initial) = start(&p, ALL, "").await;
    let state = "select (to_jsonb(s)-'last_used_at')::text from ordering_session s order by created_at limit 1";
    let consent = "select json_build_array(contact_number,allergy_answer,allergy_answered_at,wants_texts,wants_texts_at)::text from ordering_session";
    let time = "select allergy_answered_at from ordering_session";
    assert!(
        scalar::<bool>(
            &mut c,
            "select allergy_answered_at is null and wants_texts_at is null from ordering_session"
        )
        .await
    );
    let mut details = empty();
    for (input, version) in [
        (json!({"details_version":0,"pickup_name":"  Priya  "}), 1),
        (json!({"details_version":0,"pickup_name":"Priya"}), 1),
        (json!({"details_version":1,"allergy_answer":"no"}), 2),
        (json!({"details_version":1,"allergy_answer":"yes"}), 2),
        (
            json!({"details_version":2,"contact_number":"(415) 555-2671","wants_texts":true}),
            3,
        ),
    ] {
        let last = used(&mut c).await;
        let result = ok(put(&p, DETAILS, &t).json(&input)).await;
        assert!(used(&mut c).await > last);
        details["details_version"] = json!(version);
        details["pickup_name"] = json!("Priya");
        if version >= 2 {
            details["allergy_answer"] = json!("no")
        }
        if version == 3 {
            details["contact_number_last_four"] = json!("2671");
            details["wants_texts"] = json!(true)
        }
        let outcome = if input["allergy_answer"] == "yes" {
            "stale"
        } else {
            "saved"
        };
        assert_eq!(result, json!({"outcome":outcome,"details":details}));
    }
    assert!(scalar::<String>(&mut c, "select contact_number from ordering_session").await == PHONE);
    let original = scalar::<String>(&mut c, consent).await;
    for n in ["415.555.2671", "+1 415 555 2671", "14155552671"] {
        let v =
            ok(put(&p, DETAILS, &t).json(&json!({"details_version":0,"contact_number":n}))).await;
        assert_eq!(v, json!({"outcome":"saved","details":details}));
    }
    let previous: chrono::DateTime<chrono::Utc> = scalar(&mut c, time).await;
    let quote = ok(put(&p, CART, &t).json(&one(0, 112))).await;
    let frozen = stored(&mut c).await;
    assert_eq!(ok(get_session(&p, &t)).await["details"], details);
    let name = "<b>Test</b>";
    let saved =
        ok(put(&p, DETAILS, &t).json(&json!({"details_version":3,"pickup_name":name}))).await;
    assert_eq!(saved["details"]["pickup_name"], name);
    assert!(scalar::<String>(&mut c, "select pickup_name from ordering_session").await == name);
    assert!(scalar::<String>(&mut c, consent).await == original);
    for (base, answer, outcome, version, expected) in [
        (4, "yes", "saved", 5, "yes"),
        (2, "no", "stale", 5, "yes"),
        (5, "no", "saved", 6, "no"),
        (6, "uncertain", "saved", 7, "uncertain"),
    ] {
        let v =
            ok(put(&p, DETAILS, &t).json(&json!({"details_version":base,"allergy_answer":answer})))
                .await;
        assert_eq!(v["outcome"], outcome);
        assert_eq!(v["details"]["details_version"], version);
        assert_eq!(v["details"]["allergy_answer"], expected);
        assert!(scalar::<chrono::DateTime<chrono::Utc>>(&mut c, time).await > previous);
    }
    let snapshot: String = scalar(&mut c, state).await;
    invalid(
        put(&p, DETAILS, &t).json(&json!({"details_version":7,"allergy_answer":"not_answered"})),
        "allergy_answer",
        "invalid",
    )
    .await;
    for key in [
        "pickup_name",
        "contact_number",
        "allergy_answer",
        "wants_texts",
    ] {
        invalid(
            put(&p, DETAILS, &t).json(&json!({"details_version":7,key:null})),
            key,
            "invalid",
        )
        .await;
    }
    for n in [
        "0155552671",
        "4151552671",
        "415555267",
        "41555526710",
        "+44 20 7946 0958",
        "415-555-CAKE",
        "",
        "415555267１",
    ] {
        invalid(
            put(&p, DETAILS, &t).json(&json!({"details_version":7,"contact_number":n})),
            "contact_number",
            "invalid",
        )
        .await
    }
    for name in ["   ", "A\nB"] {
        invalid(
            put(&p, DETAILS, &t).json(&json!({"details_version":7,"pickup_name":name})),
            "pickup_name",
            "invalid",
        )
        .await
    }
    let read = ok(get_session(&p, &t)).await;
    let resume = ok(trusted(request(Method::POST, url(&p, ALL) + "s", &t))).await;
    for v in [&read, &resume] {
        assert!(
            v == &json!({"private_link":initial["private_link"],"session":{"expires_at":v["session"]["expires_at"]},"details":{"details_version":7,"pickup_name":name,"contact_number_last_four":"2671","allergy_answer":"uncertain","wants_texts":true},"quote":quote["quote"],"problems":[],"pending_confirmation":null,"last_outcome":null,"notices":[]})
        );
    }
    assert!(snapshot == scalar::<String>(&mut c, state).await);
    assert_eq!(stored(&mut c).await, frozen);
    exec(&mut c,"update ordering_session set created_at=now()-interval '2 days',last_used_at=now()-interval '1 day'").await;
    let old: String = scalar(&mut c, "select to_jsonb(s)::text from ordering_session s").await;
    for (path, body) in [
        (CART, cart(1, vec![])),
        (DETAILS, json!({"details_version":7})),
    ] {
        check(put(&p, path, &t).json(&body), 401, true).await;
    }
    let (fresh, _) = start(&p, ALL, &t).await;
    assert!(t != fresh);
    assert!(
        old == scalar::<String>(
            &mut c,
            "select to_jsonb(s)::text from ordering_session s order by created_at limit 1"
        )
        .await
    );
    assert_eq!(stored(&mut c).await, frozen);
    let logs = p.finish();
    for marker in [
        "Priya",
        "4155552671",
        "(415) 555-2671",
        "<b>Test</b>",
        "pickup_name",
        "contact_number",
    ] {
        assert!(!logs.iter().any(|v| v.to_string().contains(marker)));
    }
}

#[tokio::test]
async fn name_boundaries_and_private_input() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    for (base, s) in [(0, "X"), (1, "🍉")] {
        let v =
            ok(put(&p, DETAILS, &t)
                .json(&json!({"details_version":base,"pickup_name":s.repeat(60)})))
            .await;
        assert_eq!(v["details"]["pickup_name"], s.repeat(60));
        invalid(
            put(&p, DETAILS, &t)
                .json(&json!({"details_version":base+1,"pickup_name":s.repeat(61)})),
            "pickup_name",
            "too_long",
        )
        .await;
        assert_eq!(
            scalar::<i32>(
                &mut c,
                "select char_length(pickup_name) from ordering_session"
            )
            .await,
            60
        );
        denied(
            &mut c,
            "update ordering_session set pickup_name=repeat('🍉',61)",
            "23514",
        )
        .await;
    }
    let private =
        json!({"details_version":2,"pickup_name":"PrivateFixture","contact_number":"415.555.2671"});
    ok(put(&p, DETAILS, &t).json(&private)).await;
    ok(get_session(&p, &t)).await;
    let mut stale = private.clone();
    stale["wants_texts"] = json!(false);
    assert_eq!(
        ok(put(&p, DETAILS, &t).json(&stale)).await["outcome"],
        "stale"
    );
    let mut unknown = private;
    unknown["inventedKey"] = json!("inventedValue");
    invalid(put(&p, DETAILS, &t).json(&unknown), "body", "unknown_field").await;
    let mut input = one(0, 112);
    input["price"] = json!(0);
    invalid(put(&p, CART, &t).json(&input), "body", "unknown_field").await;
    let mut input = one(0, 112);
    input["lines"][0]["inventedKey"] = json!("inventedValue");
    invalid(put(&p, CART, &t).json(&input), "lines[0]", "unknown_field").await;
    let log = p.finish();
    for marker in [
        "PrivateFixture",
        "415.555.2671",
        "4155552671",
        "inventedKey",
        "inventedValue",
        "pickup_name",
        "based_on_revision",
    ] {
        assert!(!log.iter().any(|v| v.to_string().contains(marker)));
    }
}

#[tokio::test]
async fn allergy_corrections_and_text_consent() {
    let (_db, p, mut c) = setup(&[]).await;
    let (token, _) = start(&p, ALL, "").await;
    let consent = "select wants_texts_at from ordering_session";
    let allergy = "select allergy_answered_at from ordering_session";
    let send = |v: Value| put(&p, DETAILS, &token).json(&v);
    let no = ok(send(
        json!({"details_version":0,"allergy_answer":"no","wants_texts":false}),
    ))
    .await;
    assert_eq!(no["details"]["details_version"], 1);
    let initial: chrono::DateTime<chrono::Utc> = scalar(&mut c, allergy).await;
    let chosen: chrono::DateTime<chrono::Utc> = scalar(&mut c, consent).await;
    let yes = ok(send(json!({"details_version":1,"allergy_answer":"yes"}))).await;
    assert_eq!(yes["details"]["details_version"], 2);
    let later: chrono::DateTime<chrono::Utc> = scalar(&mut c, allergy).await;
    assert!(later > initial);
    let stale = ok(send(json!({"details_version":1,"allergy_answer":"no"}))).await;
    assert_eq!(stale, json!({"outcome":"stale","details":yes["details"]}));
    invalid(
        send(json!({"details_version":2,"allergy_answer":"not_answered"})),
        "allergy_answer",
        "invalid",
    )
    .await;
    assert_eq!(
        scalar::<chrono::DateTime<chrono::Utc>>(&mut c, consent).await,
        chosen
    );
    let change = ok(send(
        json!({"details_version":2,"wants_texts":true,"allergy_answer":"yes"}),
    ))
    .await;
    assert_eq!(change["details"]["details_version"], 3);
    assert!(scalar::<chrono::DateTime<chrono::Utc>>(&mut c, consent).await > chosen);
    assert_eq!(
        scalar::<chrono::DateTime<chrono::Utc>>(&mut c, allergy).await,
        later
    );
}
