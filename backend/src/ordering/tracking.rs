//! A link authorizes one read. Neither cookie access nor a session refresh is involved.
use super::{BASE64, Engine, Hmac, KeyInit, Mac, Sha256};
use crate::{
    config::Config,
    db::RestaurantTx,
    http::ordering::{instant, money},
};
use chrono::{DateTime, FixedOffset, NaiveDate, TimeDelta, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Copy)]
pub(crate) struct Links {
    key: [u8; 32],
    life: TimeDelta,
    days: i64,
}

impl Links {
    pub fn new(cfg: &Config) -> Self {
        Self {
            key: cfg.sessions.key,
            life: TimeDelta::hours(cfg.link_hours),
            days: cfg.order_link_days,
        }
    }

    pub fn verify<'a>(&self, mut headers: impl Iterator<Item = &'a [u8]>) -> Option<Uuid> {
        let value = headers.next()?;
        if headers.next().is_some() || value.len() != 80 || value[36] != b'.' {
            return None;
        }
        let text = &value[..36];
        let id = Uuid::try_parse_ascii(text).ok()?;
        if text != id.to_string().as_bytes() {
            return None;
        }
        let tag: [u8; 32] = BASE64.decode(&value[37..]).ok()?.try_into().ok()?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.key).expect("fixed length key");
        mac.update(text);
        mac.verify_slice(&tag).ok()?;
        Some(id)
    }

    fn session_live(&self, at: DateTime<Utc>, created: DateTime<Utc>) -> bool {
        at - created < self.life
    }

    fn order_live(&self, at: DateTime<Utc>, business_day: NaiveDate, zone: FixedOffset) -> bool {
        (at.with_timezone(&zone).date_naive() - business_day).num_days() <= self.days
    }

    pub async fn read(
        &self,
        tx: &mut RestaurantTx,
        id: Uuid,
    ) -> Result<Option<Value>, sqlx::Error> {
        // PostgreSQL converts the same statement instant using the location's
        // zone rules. Compare calendar dates, including across a DST change.
        let Some(row) = sqlx::query!(r#"
            SELECT s.created_at, statement_timestamp() AS "at!",
                EXTRACT(EPOCH FROM ((statement_timestamp() AT TIME ZONE l.time_zone) -
                    (statement_timestamp() AT TIME ZONE 'UTC')))::int AS "offset!",
                q.outcome AS "outcome?", o.business_date AS "day?",o.order_number AS "number?",
                o.status AS "status?",o.accepted_at AS "accepted?",o.pickup_at AS "pickup?",
                o.subtotal_cents AS "subtotal?",o.tax_cents AS "tax?",o.total_cents AS "total?",
                ARRAY(SELECT jsonb_build_object(
                    'name',line.item_name,'quantity',line.quantity,'line_total_cents',line.line_total_cents,
                    'options',ARRAY(SELECT opt->>'name' FROM jsonb_array_elements(line.options) opt))::text
                    FROM order_line line
                    WHERE line.restaurant_id=$1 AND line.location_id=$2 AND line.order_id=o.id
                    ORDER BY line.position) AS "lines!"
            FROM ordering_session s
            JOIN restaurant r ON r.id=$1 AND r.status='active'
            JOIN location l ON l.restaurant_id=$1 AND l.id=$2 AND l.status='active'
            LEFT JOIN LATERAL (
                SELECT id,outcome FROM quote
                WHERE restaurant_id=$1 AND location_id=$2 AND ordering_session_id=s.id
                ORDER BY revision DESC LIMIT 1
            ) q ON true
            LEFT JOIN customer_order o ON o.restaurant_id=$1 AND o.location_id=$2 AND o.quote_id=q.id
            WHERE s.restaurant_id=$1 AND s.location_id=$2 AND s.id=$3
        "#, tx.restaurant_id(), tx.location_id(), id)
        .fetch_optional(tx.connection()).await? else {
            return Ok(None);
        };
        let mut notices = Vec::new();
        let mut order = Value::Null;
        if let Some(day) = row.day {
            let zone = FixedOffset::east_opt(row.offset).ok_or(sqlx::Error::RowNotFound)?;
            if !self.order_live(row.at, day, zone) {
                return Ok(None);
            }
            let (
                Some(number),
                Some(status),
                Some(accepted),
                Some(pickup),
                Some(subtotal),
                Some(tax),
                Some(total),
                Some("accepted"),
            ) = (
                row.number,
                row.status,
                row.accepted,
                row.pickup,
                row.subtotal,
                row.tax,
                row.total,
                row.outcome.as_deref(),
            )
            else {
                return Err(sqlx::Error::RowNotFound);
            };
            let mut lines = Vec::new();
            for line in row.lines {
                let mut line: Value =
                    serde_json::from_str(&line).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;
                let cents = line["line_total_cents"]
                    .as_i64()
                    .ok_or(sqlx::Error::RowNotFound)?;
                line["line_total_text"] = money(cents, false).into();
                lines.push(line);
            }
            order = json!({
                "number": format!("{number:03}"),
                "status": status,
                "accepted_at": instant(accepted),
                "pickup_at": instant(pickup),
                "lines": lines,
                "subtotal_cents": subtotal, "subtotal_text": money(subtotal, false),
                "tax_cents": tax, "tax_text": money(tax, false),
                "total_cents": total, "total_text": money(total, false),
                "payment": "pay_at_pickup"
            });
        } else {
            if !self.session_live(row.at, row.created_at) {
                return Ok(None);
            }
            match row.outcome.as_deref() {
                Some("needs_staff") => notices.push(json!({"kind":"call_restaurant","text":"No order was placed. Please call the restaurant to place this order."})),
                Some("expired") => notices.push(json!({"kind":"staff_callback","text":"Simulated: staff would be asked to call the customer. Nothing was created."})),
                Some("not_accepted") | None => (),
                _ => return Err(sqlx::Error::RowNotFound),
            }
        }
        Ok(Some(
            json!({"order":order,"last_outcome":row.outcome.map(|v|json!({"outcome":v})),
            "notices":notices,"as_of":instant(row.at)}),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links() -> Links {
        Links {
            key: [1; 32],
            life: TimeDelta::hours(168),
            days: 60,
        }
    }

    #[test]
    fn only_one_canonical_link_verifies() {
        let links = links();
        let id = Uuid::parse_str("01900000-0000-7000-8003-000000000abc").unwrap();
        let hash = super::super::signature(&links.key, id);
        let value = format!("{id}.{hash}");
        let good = value.as_bytes();
        assert_eq!(links.verify([good].into_iter()), Some(id));
        assert!(links.verify([good, good].into_iter()).is_none());
        assert!(links.verify(std::iter::empty()).is_none());
        let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut alias = value.clone().into_bytes();
        let pos = alphabet.iter().position(|c| *c == alias[79]).unwrap();
        alias[79] = alphabet[pos + 1];
        let mut forged = value.clone().into_bytes();
        forged[37] = if forged[37] == b'A' { b'B' } else { b'A' };
        for bad in [
            "".to_owned(),
            value[1..].to_owned(),
            format!("{value}="),
            format!("{}.{hash}", id.to_string().to_uppercase()),
            format!("{{{id}}}.{hash}"),
            format!("{}.{hash}", Uuid::nil()),
            format!("{id}:{hash}"),
            format!("{id}.{}!", "A".repeat(42)),
            String::from_utf8(alias).unwrap(),
            String::from_utf8(forged).unwrap(),
        ] {
            assert!(links.verify([bad.as_bytes()].into_iter()).is_none());
        }
    }

    #[test]
    fn tracking_creation_cutoff_is_exclusive() {
        let start = DateTime::UNIX_EPOCH;
        let cutoff = start + TimeDelta::hours(168);
        for micros in [-1, 0, 1] {
            assert_eq!(
                links().session_live(cutoff + TimeDelta::microseconds(micros), start),
                micros < 0
            );
        }
    }

    #[test]
    fn tracking_calendar_cutoff_after_spring_forward() {
        // March 14 2027 has only 23 hours in Chicago and Los Angeles.
        // PostgreSQL supplies the offset in effect at the read, not at acceptance.
        let day = NaiveDate::from_ymd_opt(2027, 1, 13).unwrap();
        let central = FixedOffset::west_opt(5 * 3600).unwrap();
        let pacific = FixedOffset::west_opt(7 * 3600).unwrap();
        let first: DateTime<Utc> = "2027-03-15T05:00:00Z".parse().unwrap();
        assert!(links().order_live(first, day, pacific));
        for (zone, end) in [(central, first), (pacific, first + TimeDelta::hours(2))] {
            assert!(links().order_live(end - TimeDelta::microseconds(1), day, zone));
            assert!(!links().order_live(end, day, zone));
        }
    }
}
