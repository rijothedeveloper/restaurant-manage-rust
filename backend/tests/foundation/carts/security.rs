use super::*;

#[tokio::test]
async fn preflight_and_response_headers() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, _) = start(&p, ALL, "").await;
    for path in [CART, DETAILS] {
        let endpoint = url(&p, ALL) + path;
        for names in [
            "",
            "CONTENT-TYPE",
            "x-ls-request",
            "X-LS-Request, Content-Type",
            "content-type,x-ls-request",
            "content-type,x-ls-request,extra",
        ] {
            let mut req = client()
                .request(Method::OPTIONS, &endpoint)
                .header("origin", ORIGIN)
                .header("access-control-request-method", "PUT");
            if !names.is_empty() {
                req = req.header("access-control-request-headers", names)
            }
            if names.ends_with("extra") {
                check(req, 404, true).await;
                continue;
            }
            let h = check(req, 204, true).await.0;
            assert_eq!(h["access-control-allow-methods"], "PUT");
            assert_eq!(h["access-control-max-age"], "600");
            assert_eq!(
                h.get("access-control-allow-headers")
                    .map(|v| v.to_str().unwrap()),
                (!names.is_empty()).then_some("content-type, x-ls-request")
            );
            let mut vary: Vec<_> = h
                .get_all("vary")
                .iter()
                .flat_map(|v| v.to_str().unwrap().split(',').map(str::trim))
                .collect();
            vary.sort();
            assert_eq!(
                vary,
                [
                    "Access-Control-Request-Headers",
                    "Access-Control-Request-Method",
                    "Origin"
                ]
            );
        }
        for method in ["GET", "POST"] {
            check(
                client()
                    .request(Method::OPTIONS, &endpoint)
                    .header("origin", ORIGIN)
                    .header("access-control-request-method", method),
                404,
                true,
            )
            .await;
        }
        let good = if path == CART {
            one(0, 112)
        } else {
            json!({"details_version":0,"wants_texts":true})
        };
        let last = used(&mut c).await;
        check(
            request(Method::PUT, endpoint.clone(), &t)
                .header("origin", ORIGIN)
                .json(&good),
            403,
            true,
        )
        .await;
        check(
            request(Method::PUT, endpoint.clone(), &t)
                .header("origin", OTHER)
                .header("x-ls-request", "1")
                .json(&good),
            403,
            false,
        )
        .await;
        check(put_at(&p, "absent", path, &t).json(&good), 404, true).await;
        check(put(&p, path, "").json(&good), 401, true).await;
        check(put(&p, path, &t).json(&Value::Null), 400, true).await;
        assert_eq!(used(&mut c).await, last);
        let v = ok(put(&p, path, &t).json(&good)).await;
        assert_eq!(v["outcome"], if path == CART { "priced" } else { "saved" });
        let stale = if path == CART {
            cart(0, vec![])
        } else {
            json!({"details_version":0,"wants_texts":false})
        };
        assert_eq!(ok(put(&p, path, &t).json(&stale)).await["outcome"], "stale");
    }
    check(
        client()
            .request(Method::OPTIONS, url(&p, ALL))
            .header("origin", ORIGIN)
            .header("access-control-request-method", "PUT"),
        404,
        true,
    )
    .await;
    let (_db, limited, _) = setup(&[("SESSION_RATE_LIMIT_REQUESTS", "1")]).await;
    start(&limited, ALL, "").await;
    for path in [CART, DETAILS] {
        check(put(&limited, path, ""), 429, true).await;
        check(
            client()
                .put(url(&limited, ALL) + path)
                .header("origin", OTHER),
            429,
            false,
        )
        .await;
    }
}

#[tokio::test]
async fn credentials_and_isolation() {
    let (_db, p, mut c) = setup(&[]).await;
    let (t, first) = start(&p, ALL, "").await;
    let (other, _) = start(&p, ALL, "").await;
    let (night, _) = start(&p, "night-owl", "").await;
    let draft = one(0, 112);
    let update = json!({"details_version":0,"pickup_name":"Synthetic"});
    let missing = "__Host-ls-o-all-hours=invalid";
    for token in ["", missing, &night] {
        for (path, input) in [(CART, &draft), (DETAILS, &update)] {
            let (h, _) = check(
                put(&p, path, token)
                    .header("X-LS-Link", first["private_link"].as_str().unwrap())
                    .json(input),
                401,
                true,
            )
            .await;
            assert_eq!(h.contains_key("set-cookie"), token == missing);
            invalid(
                put(&p, path, token).body(vec![b' '; 16385]),
                "body",
                "too_large",
            )
            .await;
        }
        check(get_session(&p, token), 401, true).await;
        invalid(
            get_session(&p, token).body(vec![b' '; 16385]),
            "body",
            "too_large",
        )
        .await;
    }
    assert!(
        scalar::<bool>(
            &mut c,
            "select bool_and(last_used_at=created_at and details_version=0) from ordering_session"
        )
        .await
    );
    counts(&mut c, 0).await;
    for (input, f) in [
        (one(0, 201), "lines[0].item_id"),
        (
            cart(0, vec![line(101, 1, &[202])]),
            "lines[0].option_ids[0]",
        ),
    ] {
        invalid(put(&p, CART, &t).json(&input), f, "unknown").await;
    }
    let v = ok(put(&p, CART, &t).json(&draft)).await;
    let d = ok(put(&p, DETAILS, &t).json(&update)).await;
    for (code, token) in [(ALL, &other), ("night-owl", &night)] {
        let read = ok(request(Method::GET, url(&p, code), token).header("origin", ORIGIN)).await;
        assert_eq!(read["details"], empty());
        assert!(read["quote"].is_null());
        assert_eq!(
            ok(put_at(&p, code, CART, token).json(&cart(1, vec![]))).await,
            json!({"outcome":"stale","quote":null,"problems":[]})
        );
        assert_eq!(
            ok(put_at(&p, code, DETAILS, token)
                .json(&json!({"details_version":1,"wants_texts":true})))
            .await,
            json!({"outcome":"stale","details":empty()})
        );
        ok(put_at(&p, code, CART, token).json(&cart(0, vec![]))).await;
        ok(put_at(&p, code, DETAILS, token)
            .json(&json!({"details_version":0,"wants_texts":false})))
        .await;
    }
    let read = ok(get_session(&p, &t)).await;
    assert_eq!(read["quote"], v["quote"]);
    assert_eq!(read["details"], d["details"]);
}

#[tokio::test]
async fn fifty_cookies() {
    let (db, p, _) = setup(&[]).await;
    db.fixture("WITH fixture AS (INSERT INTO restaurant(name,status) VALUES ('Test','active') RETURNING id)
 INSERT INTO location(restaurant_id,name,address,time_zone,contact_number,tax_rate_thousandths,tax_method,preparation_minutes,automatic_acceptance_limit_cents,status,public_code)
 SELECT (SELECT id FROM fixture),name,address,time_zone,contact_number,tax_rate_thousandths,tax_method,preparation_minutes,automatic_acceptance_limit_cents,status,repeat('v',40) FROM location WHERE public_code='all-hours'").await;
    let code = "v".repeat(40);
    let (t, initial) = start(&p, &code, "").await;
    for index in [0, 25, 49] {
        let mut names: Vec<_> = (0..49)
            .map(|i| format!("__Host-ls-o-{i:040}={i:040}.{}", "A".repeat(43)))
            .collect();
        names.insert(index, t.clone());
        let header = names.join("; ");
        assert_eq!(header.len(), 6948);
        let v = ok(request(Method::GET, url(&p, &code), &header).header("origin", ORIGIN)).await;
        assert!(v["private_link"] == initial["private_link"]);
    }
}
