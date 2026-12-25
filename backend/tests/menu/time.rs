use super::*;

fn moment(s: &str) -> DateTime<Utc> {
    format!("2027-{s}:00Z").parse().unwrap()
}

#[tokio::test]
async fn los_angeles_occurrences() {
    let copy = with_menu().await;
    let mut c = owner(&copy).await;
    let mut tx = transaction(&copy, "all-hours").await;
    let id = tx.location_id().unwrap();
    let mut previous = None;
    for (period, when, open, next) in [
        ((0, 540, 1020), "03-13T17:00", true, None),
        ((0, 540, 1020), "03-14T16:00", true, None),
        ((0, 540, 1020), "03-14T15:59", false, Some("03-14T16:00")),
        ((0, 540, 1020), "11-07T01:00", false, Some("11-07T17:00")),
        ((7, 150, 240), "03-14T10:15", false, Some("03-14T10:30")),
        ((7, 150, 240), "03-14T10:30", true, None),
        ((7, 90, 180), "11-07T08:45", false, Some("11-07T09:30")),
        ((7, 90, 180), "11-07T09:15", false, Some("11-07T09:30")),
        ((7, 90, 180), "11-07T09:45", true, None),
        ((6, 1320, 1560), "11-07T09:30", true, None),
        ((6, 1320, 1560), "11-07T10:00", false, None),
        ((6, 1320, 1560), "03-14T09:59", true, None),
        ((6, 1320, 1560), "03-14T10:00", false, None),
        ((1, 540, 1020), "03-16T01:00", false, Some("03-22T16:00")),
        ((7, 120, 180), "03-14T09:00", false, Some("03-21T09:00")),
        ((7, 120, 180), "03-14T10:00", false, Some("03-21T09:00")),
    ] {
        if previous != Some(period) {
            let (weekday, start, end) = period;
            sqlx::query("DELETE FROM service_period WHERE location_id=$1")
                .bind(id)
                .execute(&mut c)
                .await
                .unwrap();
            sqlx::query("INSERT INTO service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute)
                SELECT restaurant_id,id,d,$3,$4,$3,$4 FROM location CROSS JOIN generate_series(1,7) d WHERE id=$1 AND ($2=0 OR d=$2)")
                .bind(id).bind(weekday).bind(start).bind(end).execute(&mut c).await.unwrap();
            previous = Some(period);
        }
        let at = moment(when);
        let h = hours(&mut tx, at, "America/Los_Angeles").await.unwrap();
        let a = availability(&h.occurrences, at, h.local_date);
        match when {
            "11-07T01:00" => assert_eq!(h.local_date.to_string(), "2027-11-06"),
            "11-07T09:30" => assert_eq!(a.business_day.to_string(), "2027-11-06"),
            "11-07T10:00" => assert_eq!(a.business_day.to_string(), "2027-11-07"),
            _ => {}
        }
        assert_eq!((a.is_open, a.can_order), (open, open), "{when}");
        assert!(a.next_start.unwrap() > at);
        if let Some(t) = next {
            assert_eq!(a.next_start, Some(moment(t)), "{when}");
        }
        if open && period.0 != 6 {
            assert!(
                h.occurrences.iter().any(|o| o.starts == at
                    || when == "11-07T09:45" && o.starts == moment("11-07T09:30"))
            );
        }
        if period.0 == 6 {
            assert_eq!(
                a.business_day,
                if open {
                    h.local_date.pred_opt().unwrap()
                } else {
                    h.local_date
                }
            );
        }
    }
}

#[tokio::test]
async fn sold_out_without_hours_resets_at_local_midnight() {
    let copy = with_menu().await;
    copy.fixture(
        "UPDATE menu_item SET sold_out_state='business_day', sold_out_business_date='2027-01-08'
         WHERE name='Masala Dosa'",
    )
    .await;
    let mut tx = transaction(&copy, "closed-cafe").await;
    let cafe = restaurants::locations(&mut tx)
        .await
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(cafe.id, CAFE);
    // Both instants are January 9 UTC, but only the second is January 9 in New York.
    for (when, sold) in [("01-09T03:00", true), ("01-09T05:00", false)] {
        let page = build_menu(&mut tx, &cafe, moment(when)).await.unwrap();
        let item = &page["categories"][0]["items"][0];
        assert_eq!(item["name"], "Masala Dosa");
        assert_eq!(item["is_sold_out"], sold, "{when}");
    }
}

#[tokio::test]
async fn sold_out_uses_the_business_day_in_the_builder() {
    let copy = with_menu().await;
    let mut tx = transaction(&copy, "night-owl").await;
    let l = restaurants::locations(&mut tx)
        .await
        .unwrap()
        .pop()
        .unwrap();
    let mut c = owner(&copy).await;
    let changed=sqlx::query("UPDATE menu_item SET sold_out_state='business_day',sold_out_business_date='2027-01-08' WHERE id=$1")
        .bind(BIRYANI).execute(&mut c).await.unwrap();
    assert_eq!(changed.rows_affected(), 1);
    copy.fixture("UPDATE menu_item SET sold_out_state='until_restored' WHERE name='Kulfi'")
        .await;
    // Friday dinner, Saturday 00:15 and Saturday 01:00 in Chicago.
    for (when, sold) in [
        ("01-09T01:00", true),
        ("01-09T06:15", true),
        ("01-09T07:00", false),
    ] {
        let page = build_menu(&mut tx, &l, moment(when)).await.unwrap();
        let items = &page["categories"][0]["items"];
        assert_eq!(items[0]["id"], BIRYANI.to_string());
        assert_eq!(items[0]["is_sold_out"], sold);
        assert_eq!(items[2]["is_sold_out"], true);
    }
}
