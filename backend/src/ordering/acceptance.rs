//! One decision under the session, latest quote and location locks, in that order.
use super::{
    cart::{self, Quote, Snapshot},
    details::{self, Details},
};
use crate::{db::RestaurantTx, menu};
use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use std::time::Duration;
use uuid::Uuid;

pub struct Rules {
    pub max_quantity: i64,
    pub number_limit: i64,
    pub window: Duration,
}

pub struct Order {
    pub number: i32,
    pub total: i64,
    pub minutes: i32,
}
pub enum Outcome {
    Accepted(Order),
    Refused(String, String),
    Incomplete(Vec<&'static str>),
    Reconfirm(Vec<&'static str>, Box<Quote>, Details),
}
pub enum Error {
    Inactive,
    Limited,
    Internal,
    Database(sqlx::Error),
}
impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}
type Result<T> = std::result::Result<T, Error>;

pub async fn order(tx: &mut RestaurantTx, q: &Quote) -> Result<Order> {
    Ok(sqlx::query_as!(Order,"SELECT o.order_number AS number,o.total_cents AS total,q.preparation_minutes AS minutes
        FROM customer_order o JOIN quote q ON q.id=o.quote_id AND q.restaurant_id=o.restaurant_id AND q.location_id=o.location_id
        WHERE o.restaurant_id=$1 AND o.location_id=$2 AND o.quote_id=$3",tx.restaurant_id(),tx.location_id(),q.id)
        .fetch_one(tx.connection()).await?)
}

// The session and latest revision are locked. Do not request location data
// until the customer has confirmed this complete revision.
#[derive(PartialEq, Debug)]
enum Initial {
    Existing,
    Refused(String, String),
    Stale(Vec<&'static str>),
    Missing(Vec<&'static str>),
    Proceed,
}
fn initial(
    quote: Option<&Quote>,
    refusal: Option<(String, String)>,
    d: &Details,
    rev: i32,
    version: i32,
) -> Initial {
    if quote.is_some_and(|q| q.outcome.as_deref() == Some("accepted")) {
        return Initial::Existing;
    }
    if let Some((kind, reason)) = refusal {
        return Initial::Refused(kind, reason);
    }
    let Some(q) = quote else {
        return Initial::Missing(vec!["cart"]);
    };
    let mut changed = vec![];
    if rev != q.revision {
        changed.push("revision")
    }
    if version != d.details_version {
        changed.push("details")
    }
    if !changed.is_empty() {
        return Initial::Stale(changed);
    }
    let mut missing = vec![];
    if q.snapshot.lines.is_empty() {
        missing.push("cart")
    }
    if d.allergy_answer == "not_answered" {
        missing.push("allergy_answer")
    }
    if d.pickup_name.is_none() {
        missing.push("pickup_name")
    }
    if d.contact_number.is_none() {
        missing.push("contact_number")
    }
    if q.snapshot
        .problems
        .as_array()
        .is_some_and(|p| p.iter().any(|x| x["kind"] != "needs_staff"))
    {
        missing.push("cart_problem")
    }
    if missing.is_empty() {
        Initial::Proceed
    } else {
        Initial::Missing(missing)
    }
}

struct State {
    order_counter_date: Option<NaiveDate>,
    order_counter: i32,
}
impl State {
    fn next(&self, day: NaiveDate) -> Result<i32> {
        if self.order_counter_date == Some(day) {
            self.order_counter.checked_add(1).ok_or(Error::Internal)
        } else {
            Ok(1)
        }
    }
}
async fn lock_state(tx: &mut RestaurantTx) -> Result<State> {
    sqlx::query_as!(
        State,
        "SELECT order_counter_date, order_counter FROM location_ordering_state
        WHERE restaurant_id=$1 AND location_id=$2 FOR UPDATE",
        tx.restaurant_id(),
        tx.location_id()
    )
    .fetch_optional(tx.connection())
    .await?
    .ok_or(Error::Internal)
}

async fn advance(tx: &mut RestaurantTx) -> Result<()> {
    sqlx::query!("UPDATE location_ordering_state SET change_counter=change_counter+1 WHERE restaurant_id=$1 AND location_id=$2",tx.restaurant_id(),tx.location_id()).execute(tx.connection()).await?;
    Ok(())
}

struct Decision {
    at: DateTime<Utc>,
    day: NaiveDate,
    pickup: DateTime<Utc>,
    state: State,
}

async fn write_order(
    tx: &mut RestaurantTx,
    q: &Quote,
    d: &Details,
    when: Decision,
) -> Result<Order> {
    let r = tx.restaurant_id();
    let l = tx.location_id();
    let number = when.state.next(when.day)?;
    sqlx::query!("UPDATE location_ordering_state SET order_counter_date=$3,order_counter=$4 WHERE restaurant_id=$1 AND location_id=$2",r,l,when.day,number).execute(tx.connection()).await?;
    let id=sqlx::query_scalar!("INSERT INTO customer_order(restaurant_id,location_id,quote_id,order_number,business_date,status,version,
        pickup_name,contact_number,subtotal_cents,taxable_subtotal_cents,tax_cents,total_cents,tax_rate_thousandths,tax_method,accepted_at,pickup_at)
        SELECT restaurant_id,location_id,id,$4,$5,'accepted',1,$6,$7,subtotal_cents,taxable_subtotal_cents,tax_cents,total_cents,tax_rate_thousandths,tax_method,$8,$9
        FROM quote WHERE restaurant_id=$1 AND location_id=$2 AND id=$3 RETURNING id",r,l,q.id,number,when.day,d.pickup_name,d.contact_number,when.at,when.pickup)
        .fetch_one(tx.connection()).await?;
    sqlx::query!("INSERT INTO order_line(restaurant_id,location_id,order_id,position,menu_item_id,item_name,quantity,base_price_cents,
        unit_price_cents,line_total_cents,is_taxable,options)
        SELECT restaurant_id,location_id,$4,position,menu_item_id,item_name,quantity,base_price_cents,unit_price_cents,line_total_cents,is_taxable,options
        FROM quote_line WHERE restaurant_id=$1 AND location_id=$2 AND quote_id=$3",r,l,q.id,id).execute(tx.connection()).await?;
    sqlx::query!("INSERT INTO order_event(restaurant_id,location_id,order_id,action,to_status,order_version,ordering_session_id,occurred_at)
        SELECT restaurant_id,location_id,$4,'accepted','accepted',1,ordering_session_id,$5 FROM quote WHERE restaurant_id=$1 AND location_id=$2 AND id=$3",
        r,l,q.id,id,when.at).execute(tx.connection()).await?;
    Ok(Order {
        number,
        total: q.snapshot.total,
        minutes: q.snapshot.minutes,
    })
}

// The next read is selected by the first rule that still needs input.
// A refusal never requires a later read, even when pricing would fail.
#[derive(PartialEq, Debug)]
enum Eligibility {
    Hours,
    Price,
    Reconfirm(Vec<&'static str>),
    Pickup,
    Refuse(&'static str, &'static str),
    Accept,
}
fn evaluate(
    d: &Details,
    s: &Snapshot,
    limit: i64,
    now: Option<&menu::Availability>,
    fresh: Option<&Snapshot>,
    pickup: Option<&menu::Availability>,
) -> Eligibility {
    use Eligibility::*;
    if d.allergy_answer != "no" {
        return Refuse("needs_staff", "allergy");
    }
    let Some(now) = now else { return Hours };
    if let Some(reason) = now.reason() {
        return Refuse("not_accepted", reason);
    }
    let Some(fresh) = fresh else { return Price };
    let changes = s.changes(fresh);
    if !changes.is_empty() {
        return Reconfirm(changes);
    }
    let Some(pickup) = pickup else { return Pickup };
    if !pickup.is_open {
        return Refuse("not_accepted", "closed_at_pickup");
    }
    if s.problems
        .as_array()
        .is_some_and(|p| p.iter().any(|x| x["kind"] == "needs_staff"))
    {
        Refuse("needs_staff", "item_needs_staff")
    } else if s.subtotal > limit {
        Refuse("needs_staff", "large_order")
    } else {
        Accept
    }
}

pub async fn confirm(
    tx: &mut RestaurantTx,
    session: Uuid,
    revision: i32,
    version: i32,
    rules: &Rules,
) -> Result<(Outcome, bool)> {
    let r = tx.restaurant_id();
    let l = tx.location_id();
    let d = details::read(tx, session).await?;
    let latest = cart::latest(tx, session).await?;
    let refusal = if let Some(q) = &latest
        && q.outcome.as_deref() != Some("accepted")
    {
        sqlx::query!(
            r#"SELECT outcome AS "kind!",outcome_reason AS "reason!" FROM quote
            WHERE restaurant_id=$1 AND location_id=$2 AND ordering_session_id=$3
            AND revision=$4 AND status='not_accepted'"#,
            r,
            l,
            session,
            revision
        )
        .fetch_optional(tx.connection())
        .await?
        .map(|row| (row.kind, row.reason))
    } else {
        None
    };
    let first = initial(latest.as_ref(), refusal, &d, revision, version);
    let q = match first {
        Initial::Missing(fields) => return Ok((Outcome::Incomplete(fields), false)),
        Initial::Existing => {
            return Ok((
                Outcome::Accepted(order(tx, &latest.ok_or(Error::Internal)?).await?),
                false,
            ));
        }
        Initial::Refused(kind, reason) => return Ok((Outcome::Refused(kind, reason), false)),
        Initial::Stale(fields) => {
            return Ok((
                Outcome::Reconfirm(fields, Box::new(latest.ok_or(Error::Internal)?), d),
                false,
            ));
        }
        Initial::Proceed => latest.ok_or(Error::Internal)?,
    };

    // Never bootstrap counters if there is evidence of an earlier decision.
    sqlx::query!("INSERT INTO location_ordering_state(restaurant_id,location_id)
        SELECT $1,$2 WHERE NOT EXISTS(SELECT FROM quote WHERE restaurant_id=$1 AND location_id=$2 AND outcome IS NOT NULL)
        ON CONFLICT (location_id) DO NOTHING",r,l).execute(tx.connection()).await?;
    let state = lock_state(tx).await?;
    let loc=sqlx::query!(r#"SELECT clock_timestamp() AS "at!",l.time_zone,l.tax_rate_thousandths,l.tax_method,l.preparation_minutes,l.automatic_acceptance_limit_cents
        FROM location l JOIN restaurant r ON l.restaurant_id=r.id WHERE l.restaurant_id=$1 AND l.id=$2 AND r.status='active' AND l.status='active'"#,r,l)
        .fetch_optional(tx.connection()).await?.ok_or(Error::Inactive)?;
    let at = loc.at;
    let pickup = at
        .checked_add_signed(TimeDelta::minutes(i64::from(q.snapshot.minutes)))
        .ok_or(Error::Internal)?;
    let (mut now, mut fresh, mut later) = (None, None, None);
    let result = loop {
        match evaluate(
            &d,
            &q.snapshot,
            loc.automatic_acceptance_limit_cents,
            now.as_ref(),
            fresh.as_ref(),
            later.as_ref(),
        ) {
            Eligibility::Hours => {
                let h = menu::hours(tx, at, &loc.time_zone).await?;
                now = Some(menu::availability(&h.occurrences, at, h.local_date));
            }
            Eligibility::Price => {
                let day = now.as_ref().ok_or(Error::Internal)?.business_day;
                fresh = Some(
                    cart::price(
                        tx,
                        &q.snapshot.rebuild(),
                        day,
                        loc.tax_rate_thousandths,
                        loc.tax_method.clone(),
                        loc.preparation_minutes,
                        rules.max_quantity,
                    )
                    .await
                    .map_err(|e| match e {
                        cart::Error::Database(e) => Error::Database(e),
                        _ => Error::Internal,
                    })?,
                );
            }
            Eligibility::Reconfirm(changes) => {
                let revision = revision.checked_add(1).ok_or(Error::Internal)?;
                let snapshot = fresh.ok_or(Error::Internal)?;
                let id = cart::store(tx, session, revision, &snapshot).await?;
                let quote = Quote {
                    id,
                    revision,
                    snapshot,
                    outcome: None,
                    reason: None,
                };
                return Ok((Outcome::Reconfirm(changes, Box::new(quote), d), false));
            }
            Eligibility::Pickup => {
                let h = menu::hours(tx, pickup, &loc.time_zone).await?;
                later = Some(menu::availability(&h.occurrences, pickup, h.local_date));
            }
            Eligibility::Refuse(kind, reason) => break Err((kind, reason)),
            Eligibility::Accept => {
                break Ok(Decision {
                    at,
                    pickup,
                    state,
                    day: now.ok_or(Error::Internal)?.business_day,
                });
            }
        }
    };
    let since = at - TimeDelta::from_std(rules.window).map_err(|_| Error::Internal)?;
    let count=sqlx::query_scalar!(r#"SELECT count(*) AS "n!" FROM quote WHERE restaurant_id=$1 AND location_id=$2 AND outcome IS NOT NULL
        AND decided_contact_number=$3 AND decided_at>$4"#,r,l,d.contact_number,since).fetch_one(tx.connection()).await?;
    if count >= rules.number_limit {
        return Err(Error::Limited);
    }
    let (status, kind, reason, answer) = match result {
        Ok(when) => (
            "accepted",
            "accepted",
            None,
            Outcome::Accepted(write_order(tx, &q, &d, when).await?),
        ),
        Err((kind, reason)) => (
            "not_accepted",
            kind,
            Some(reason),
            Outcome::Refused(kind.into(), reason.into()),
        ),
    };
    sqlx::query!("UPDATE quote SET status=$4,outcome=$5,outcome_reason=$6,decided_at=$7,decided_contact_number=$8
        WHERE restaurant_id=$1 AND location_id=$2 AND id=$3",r,l,q.id,status,kind,reason,at,d.contact_number).execute(tx.connection()).await?;
    advance(tx).await?;
    Ok((answer, true))
}

pub async fn alerted(tx: &mut RestaurantTx, session: Uuid) -> Result<bool> {
    Ok(sqlx::query_scalar!(r#"SELECT EXISTS(SELECT FROM order_event WHERE restaurant_id=$1 AND location_id=$2 AND ordering_session_id=$3 AND action='allergy_disclosed') AS "yes!""#,tx.restaurant_id(),tx.location_id(),session).fetch_one(tx.connection()).await?)
}

pub async fn late(
    tx: &mut RestaurantTx,
    session: Uuid,
    answer: Option<&str>,
) -> Result<Option<bool>> {
    let r = tx.restaurant_id();
    let l = tx.location_id();
    let Some(o) = sqlx::query!(
        "SELECT o.id,o.status,o.version FROM customer_order o JOIN quote q
        ON q.id=o.quote_id AND q.location_id=o.location_id AND q.restaurant_id=o.restaurant_id
        WHERE o.restaurant_id=$1 AND o.location_id=$2 AND q.ordering_session_id=$3 FOR UPDATE OF o",
        r,
        l,
        session
    )
    .fetch_optional(tx.connection())
    .await?
    else {
        return Ok(None);
    };
    lock_state(tx).await?;
    if !matches!(answer, Some("yes" | "uncertain")) || o.status == "collected" {
        return Ok(Some(false));
    }
    if !alerted(tx, session).await? {
        let version=sqlx::query_scalar!("UPDATE customer_order SET version=version+1 WHERE restaurant_id=$1 AND location_id=$2 AND id=$3 RETURNING version",r,l,o.id).fetch_one(tx.connection()).await?;
        sqlx::query!("INSERT INTO order_event(restaurant_id,location_id,order_id,action,from_status,to_status,allergy_answer,order_version,ordering_session_id,occurred_at)
            VALUES($1,$2,$3,'allergy_disclosed',$4,$4,$5,$6,$7,clock_timestamp())",r,l,o.id,o.status,answer,version,session).execute(tx.connection()).await?;
        advance(tx).await?;
    }
    Ok(Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cart::tests::sample;
    use serde_json::json;
    fn details() -> Details {
        Details {
            details_version: 1,
            pickup_name: Some("Test".into()),
            contact_number: Some("+14155550101".into()),
            allergy_answer: "no".into(),
            wants_texts: None,
        }
    }
    #[test]
    fn first_match_before_location() {
        let mut q = Quote {
            id: Uuid::nil(),
            revision: 2,
            snapshot: sample(),
            outcome: Some("accepted".into()),
            reason: None,
        };
        let mut d = details();
        let old = || Some(("needs_staff".into(), "allergy".into()));
        assert_eq!(initial(Some(&q), old(), &d, 1, 0), Initial::Existing);
        q.outcome = None;
        assert!(matches!(
            initial(Some(&q), old(), &d, 1, 0),
            Initial::Refused(..)
        ));
        assert_eq!(
            initial(None, None, &d, 1, 0),
            Initial::Missing(vec!["cart"])
        );
        d.allergy_answer = "yes".into();
        assert_eq!(
            initial(Some(&q), None, &d, 1, 0),
            Initial::Stale(vec!["revision", "details"])
        );
        d.allergy_answer = "not_answered".into();
        assert_eq!(
            initial(Some(&q), None, &d, 2, 1),
            Initial::Missing(vec!["allergy_answer", "cart_problem"])
        );
        q.snapshot.problems = json!([]);
        d = details();
        assert_eq!(initial(Some(&q), None, &d, 2, 1), Initial::Proceed);
    }
    #[test]
    fn first_match_after_lock_and_overnight_cutoff() {
        use Eligibility::*;
        let midnight = DateTime::from_timestamp(0, 0).unwrap();
        let minute = TimeDelta::minutes;
        let day = (midnight - minute(1)).date_naive();
        let period = menu::Occurrence {
            date: day,
            opens: midnight - minute(60),
            starts: midnight - minute(60),
            stops: midnight + minute(30),
            closes: midnight + minute(60),
        };
        let at = |n| menu::availability(&[period], midnight + minute(n), midnight.date_naive());
        let now = at(20);
        assert_eq!(now.business_day, day);
        let state = State {
            order_counter_date: Some(day),
            order_counter: 41,
        };
        assert_eq!(state.next(day).ok(), Some(42));
        assert_eq!(state.next(midnight.date_naive()).ok(), Some(1));
        let mut s = sample();
        s.problems = json!([]);
        let mut other = sample();
        other.total += 1;
        let mut d = details();
        d.allergy_answer = "yes".into();
        let none = menu::availability(&[], midnight, day);
        assert_eq!(
            evaluate(&d, &s, 0, Some(&none), None, None),
            Refuse("needs_staff", "allergy")
        );
        d = details();
        assert_eq!(
            evaluate(&d, &s, 0, Some(&at(30)), Some(&other), None),
            Refuse("not_accepted", "outside_hours")
        );
        assert!(matches!(
            evaluate(&d, &s, 0, Some(&now), Some(&other), Some(&at(60))),
            Reconfirm(_)
        ));
        assert_eq!(
            evaluate(&d, &s, 0, Some(&now), Some(&s), Some(&at(60))),
            Refuse("not_accepted", "closed_at_pickup")
        );
        let decide =
            |s: &Snapshot, limit| evaluate(&d, s, limit, Some(&now), Some(s), Some(&at(59)));
        assert_eq!(decide(&s, s.subtotal), Accept);
        assert_eq!(
            decide(&s, s.subtotal - 1),
            Refuse("needs_staff", "large_order")
        );
        s.problems = json!([{"kind":"needs_staff"}]);
        assert_eq!(decide(&s, 0), Refuse("needs_staff", "item_needs_staff"));
    }
}
