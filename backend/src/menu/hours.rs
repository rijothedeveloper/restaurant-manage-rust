use crate::db::RestaurantTx;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Period {
    pub weekday: i32,
    pub opens_minute: i32,
    pub closes_minute: i32,
    pub ordering_starts_minute: i32,
    pub ordering_stops_minute: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct Occurrence {
    pub date: NaiveDate,
    pub opens: DateTime<Utc>,
    pub closes: DateTime<Utc>,
    pub starts: DateTime<Utc>,
    pub stops: DateTime<Utc>,
}

pub struct Hours {
    pub periods: Vec<Period>,
    pub occurrences: Vec<Occurrence>,
    pub local_date: NaiveDate,
}

pub async fn hours(
    tx: &mut RestaurantTx,
    at: DateTime<Utc>,
    zone: &str,
) -> Result<Hours, sqlx::Error> {
    let local_date = sqlx::query_scalar!(
        r#"SELECT ($1::timestamptz AT TIME ZONE $2::text)::date AS "day!""#,
        at,
        zone
    )
    .fetch_one(tx.connection())
    .await?;
    // Resolve wall-clock minutes before applying the zone, including times past midnight.
    let rows=sqlx::query!(r#"
        WITH days AS (SELECT $3::date + n AS d FROM generate_series(-1,14) n)
        SELECT weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute,d AS "date!",
            (d + make_interval(mins=>opens_minute)) AT TIME ZONE $4::text AS "opens!",
            (d + make_interval(mins=>closes_minute)) AT TIME ZONE $4::text AS "closes!",
            (d + make_interval(mins=>ordering_starts_minute)) AT TIME ZONE $4::text AS "starts!",
            (d + make_interval(mins=>ordering_stops_minute)) AT TIME ZONE $4::text AS "stops!"
        FROM service_period JOIN days ON weekday = extract(isodow FROM d)
        WHERE restaurant_id=$1 AND location_id=$2
        ORDER BY weekday,opens_minute,d"#,
        tx.restaurant_id(),tx.location_id(),local_date,zone
    ).fetch_all(tx.connection()).await?;
    let mut periods: Vec<Period> = Vec::new();
    let mut occurrences = Vec::new();
    for r in rows {
        if periods
            .last()
            .is_none_or(|p| (p.weekday, p.opens_minute) != (r.weekday, r.opens_minute))
        {
            periods.push(Period {
                weekday: r.weekday,
                opens_minute: r.opens_minute,
                closes_minute: r.closes_minute,
                ordering_starts_minute: r.ordering_starts_minute,
                ordering_stops_minute: r.ordering_stops_minute,
            });
        }
        occurrences.push(Occurrence {
            date: r.date,
            opens: r.opens,
            closes: r.closes,
            starts: r.starts,
            stops: r.stops,
        });
    }
    Ok(Hours {
        local_date,
        periods,
        occurrences,
    })
}

pub struct Availability {
    pub is_open: bool,
    pub can_order: bool,
    has_hours: bool,
    pub next_start: Option<DateTime<Utc>>,
    pub business_day: NaiveDate,
}
impl Availability {
    pub fn reason(&self) -> Option<&'static str> {
        if self.can_order {
            None
        } else if self.has_hours {
            Some("outside_hours")
        } else {
            Some("no_hours")
        }
    }
}

pub fn availability(periods: &[Occurrence], at: DateTime<Utc>, today: NaiveDate) -> Availability {
    let open_day = periods
        .iter()
        .filter(|p| p.opens <= at && at < p.closes)
        .map(|p| p.date)
        .min();
    let last_close = periods
        .iter()
        .filter(|p| p.date == today)
        .map(|p| p.closes)
        .max();
    let business_day = open_day.unwrap_or_else(|| {
        if last_close.is_some_and(|end| end <= at) {
            today.succ_opt().expect("business date in range")
        } else {
            today
        }
    });
    Availability {
        is_open: open_day.is_some(),
        has_hours: !periods.is_empty(),
        can_order: periods.iter().any(|p| p.starts <= at && at < p.stops),
        next_start: periods
            .iter()
            .filter(|p| p.starts > at && p.stops > p.starts)
            .map(|p| p.starts)
            .min(),
        business_day,
    }
}

pub fn sold_out(state: &str, date: Option<NaiveDate>, day: NaiveDate) -> bool {
    state == "until_restored" || (state == "business_day" && date == Some(day))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    fn at(hour: i64) -> DateTime<Utc> {
        "2027-01-04T00:00:00Z".parse::<DateTime<Utc>>().unwrap() + Duration::hours(hour)
    }
    fn period(start: i64, end: i64) -> Occurrence {
        Occurrence {
            date: at(start).date_naive(),
            opens: at(start),
            closes: at(end),
            starts: at(start),
            stops: at(end),
        }
    }
    fn state(ps: &[Occurrence], t: DateTime<Utc>) -> Availability {
        let a = availability(ps, t, t.date_naive());
        assert!(a.next_start.is_none_or(|n| n > t));
        a
    }
    #[test]
    fn boundaries_and_split_service() {
        let ps = [
            Occurrence {
                starts: at(10),
                stops: at(13),
                ..period(9, 14)
            },
            period(17, 21),
        ];
        for (hour, prior, open, order) in [
            (9, true, false, false),
            (9, false, true, false),
            (10, true, true, false),
            (10, false, true, true),
            (13, true, true, true),
            (13, false, true, false),
            (14, true, true, false),
            (14, false, false, false),
        ] {
            let a = state(&ps, at(hour) - Duration::seconds(i64::from(prior)));
            assert_eq!((a.is_open, a.can_order), (open, order));
        }
        let lunch = state(&ps, at(15));
        assert!(!lunch.is_open && !lunch.can_order);
        assert_eq!(lunch.next_start, Some(at(17)));
        assert_eq!(lunch.reason(), Some("outside_hours"));
        assert_eq!(lunch.business_day, at(0).date_naive());
        assert_eq!(state(&ps, at(21)).business_day, at(24).date_naive());
    }

    #[test]
    fn midnight_overlap_and_sold_out() {
        let today = at(0).date_naive();
        let tomorrow = at(24).date_naive();
        let daily = [period(0, 24), period(24, 48)];
        for t in [at(24) - Duration::seconds(1), at(24)] {
            assert!(state(&daily, t).is_open);
            let empty = state(&[], t);
            assert_eq!(empty.business_day, t.date_naive());
            assert!(!empty.can_order && !empty.is_open);
            assert_eq!(empty.next_start, None);
            assert_eq!(empty.reason(), Some("no_hours"));
        }
        let ps = [period(11, 14), period(18, 26), period(25, 28)];
        for hour in [12, 19, 24, 25, 26, 27, 28] {
            let a = state(&ps, at(hour));
            assert_eq!(a.is_open, hour < 28);
            assert_eq!(
                a.business_day,
                if hour < 26 {
                    today
                } else if hour < 28 {
                    tomorrow
                } else {
                    at(48).date_naive()
                }
            );
            assert_eq!(
                sold_out("business_day", Some(today), a.business_day),
                hour < 26
            );
            assert!(sold_out("until_restored", None, a.business_day));
            assert!(!sold_out("available", None, a.business_day));
        }
        assert!(!sold_out("business_day", Some(tomorrow), today));
        let closed = state(&ps[..2], at(26));
        assert!(!closed.is_open);
        assert_eq!(closed.business_day, tomorrow);
    }

    #[test]
    fn lost_window_and_next_week() {
        let week = period(177, 185);
        for stop in [8, 9] {
            let lost = Occurrence {
                stops: at(stop),
                ..period(9, 10)
            };
            for moment in [8, 9, 10] {
                let a = state(&[lost, week], at(moment));
                assert!(!a.can_order);
                assert_eq!(a.next_start, Some(week.starts));
            }
        }
        let a = state(&[period(9, 17), week], at(9));
        assert!(a.can_order);
        assert_eq!(a.next_start, Some(week.starts));
    }
}
