//! Price under the session lock. The priced lines retain every input in menu option order.
use crate::{db::RestaurantTx, menu, pricing};
use serde_json::{Value, json};
use uuid::Uuid;

pub struct Cart {
    pub based_on: i32,
    pub lines: Vec<pricing::Line>,
}

pub struct Quote {
    pub id: Uuid,
    pub outcome: Option<String>,
    pub reason: Option<String>,
    pub revision: i32,
    pub snapshot: Snapshot,
}

#[derive(PartialEq)]
pub struct Snapshot {
    pub lines: Vec<pricing::PricedLine>,
    pub subtotal: i64,
    taxable: i64,
    pub tax: i64,
    pub total: i64,
    rate: i32,
    method: String,
    pub minutes: i32,
    pub problems: Value,
}

pub enum Error {
    Inactive,
    Pricing(pricing::Error),
    Database(sqlx::Error),
}
impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}

fn problem(p: &pricing::Problem) -> Value {
    use pricing::Problem::*;
    let (kind, line, group, option, alternatives) = match p {
        Unavailable { line, alternatives } => {
            ("unavailable", line, None, None, alternatives.as_slice())
        }
        SoldOut { line, alternatives } => ("sold_out", line, None, None, alternatives.as_slice()),
        OptionUnavailable {
            line,
            group_id,
            option_id,
        } => (
            "option_unavailable",
            line,
            Some(group_id),
            Some(option_id),
            &[][..],
        ),
        ChoiceRequired { line, group_id } => {
            ("choice_required", line, Some(group_id), None, &[][..])
        }
        TooManyOptions { line, group_id } => {
            ("too_many_options", line, Some(group_id), None, &[][..])
        }
        Quantity { line } => ("quantity", line, None, None, &[][..]),
        NeedsStaff { line } => ("needs_staff", line, None, None, &[][..]),
    };
    let alternatives: Vec<_> = alternatives
        .iter()
        .map(|a| json!({"item_id":a.item_id.to_string(),"name":a.name}))
        .collect();
    json!({"kind":kind,"line":line,"group_id":group.map(Uuid::to_string),"option_id":option.map(Uuid::to_string),"alternatives":alternatives})
}

#[derive(serde::Deserialize)]
struct StoredOption {
    option_id: String,
    name: String,
    price_added_cents: i64,
}

fn decode(e: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> sqlx::Error {
    sqlx::Error::Decode(e.into())
}

pub async fn latest(tx: &mut RestaurantTx, session: Uuid) -> Result<Option<Quote>, sqlx::Error> {
    let r = tx.restaurant_id();
    let l = tx.location_id();
    let Some(q) = sqlx::query!(
    r#"SELECT id,outcome,outcome_reason,revision,subtotal_cents,taxable_subtotal_cents,tax_cents,total_cents,
    tax_rate_thousandths,tax_method,preparation_minutes,problems::text AS "problems!"
    FROM quote WHERE restaurant_id=$1 AND location_id=$2 AND ordering_session_id=$3 ORDER BY revision DESC LIMIT 1 FOR UPDATE"#,
    r, l, session
    ).fetch_optional(tx.connection()).await? else {
        return Ok(None);
    };
    let rows = sqlx::query!(
        r#"SELECT menu_item_id,item_name,quantity,base_price_cents,is_taxable,unit_price_cents,
        line_total_cents,options::text AS "options!" FROM quote_line
        WHERE restaurant_id=$1 AND location_id=$2 AND quote_id=$3 ORDER BY position"#,
        r,
        l,
        q.id
    )
    .fetch_all(tx.connection())
    .await?;
    let mut lines = Vec::with_capacity(rows.len());
    for row in rows {
        let stored: Vec<StoredOption> = serde_json::from_str(&row.options).map_err(decode)?;
        let mut options = Vec::with_capacity(stored.len());
        for o in stored {
            options.push(pricing::PricedOption {
                option_id: Uuid::parse_str(&o.option_id).map_err(decode)?,
                name: o.name,
                price_added_cents: o.price_added_cents,
            });
        }
        lines.push(pricing::PricedLine {
            item_id: row.menu_item_id,
            name: row.item_name,
            quantity: row.quantity,
            base_price_cents: row.base_price_cents,
            is_taxable: row.is_taxable,
            options,
            unit_price_cents: row.unit_price_cents,
            total_cents: row.line_total_cents,
        });
    }
    Ok(Some(Quote {
        revision: q.revision,
        id: q.id,
        outcome: q.outcome,
        reason: q.outcome_reason,
        snapshot: Snapshot {
            lines,
            subtotal: q.subtotal_cents,
            taxable: q.taxable_subtotal_cents,
            tax: q.tax_cents,
            total: q.total_cents,
            rate: q.tax_rate_thousandths,
            method: q.tax_method,
            minutes: q.preparation_minutes,
            problems: serde_json::from_str(&q.problems).map_err(decode)?,
        },
    }))
}

pub(super) async fn store(
    tx: &mut RestaurantTx,
    session: Uuid,
    revision: i32,
    s: &Snapshot,
) -> Result<Uuid, sqlx::Error> {
    let r = tx.restaurant_id();
    let l = tx.location_id();
    if revision > 1 {
        sqlx::query!(
        "UPDATE quote SET status='superseded' WHERE restaurant_id=$1 AND location_id=$2 AND ordering_session_id=$3 AND status='current'",
        r, l, session
        )
        .execute(tx.connection()).await?;
    }
    let id = sqlx::query_scalar!(
        "INSERT INTO quote(restaurant_id,location_id,ordering_session_id,revision,status,
        subtotal_cents,taxable_subtotal_cents,tax_cents,total_cents,
        tax_rate_thousandths,tax_method,preparation_minutes,problems)
     VALUES ($1,$2,$3,$4,'current',$5,$6,$7,$8,$9,$10,$11,$12::text::jsonb) RETURNING id",
        r,
        l,
        session,
        revision,
        s.subtotal,
        s.taxable,
        s.tax,
        s.total,
        s.rate,
        s.method,
        s.minutes,
        s.problems.to_string()
    )
    .fetch_one(tx.connection())
    .await?;
    for (i, line) in s.lines.iter().enumerate() {
        let options: Value = line
            .options
            .iter()
            .map(|o| {
                json!({
                    "option_id": o.option_id.to_string(),
                    "name": o.name,
                    "price_added_cents": o.price_added_cents
                })
            })
            .collect();
        sqlx::query!(
            "INSERT INTO quote_line(restaurant_id,location_id,quote_id,position,
            menu_item_id,item_name,quantity,base_price_cents,unit_price_cents,
            line_total_cents,is_taxable,options)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12::text::jsonb)",
            r,
            l,
            id,
            i as i32,
            line.item_id,
            line.name,
            line.quantity,
            line.base_price_cents,
            line.unit_price_cents,
            line.total_cents,
            line.is_taxable,
            options.to_string()
        )
        .execute(tx.connection())
        .await?;
    }
    Ok(id)
}

pub(super) async fn price(
    tx: &mut RestaurantTx,
    lines: &[pricing::Line],
    day: chrono::NaiveDate,
    rate: i32,
    method: String,
    minutes: i32,
    max_quantity: i64,
) -> Result<Snapshot, Error> {
    let menu = menu::whole_menu(tx).await?;
    let price =
        pricing::price(lines, &menu, day, rate.into(), max_quantity).map_err(Error::Pricing)?;
    let snapshot = Snapshot {
        lines: price.lines,
        subtotal: price.subtotal_cents,
        taxable: price.taxable_subtotal_cents,
        tax: price.tax_cents,
        total: price.total_cents,
        rate,
        method,
        minutes,
        problems: price.problems.iter().map(problem).collect(),
    };
    Ok(snapshot)
}

pub async fn replace(
    tx: &mut RestaurantTx,
    session: Uuid,
    cart: Cart,
    max_quantity: i64,
) -> Result<(&'static str, Option<Quote>), Error> {
    let old = latest(tx, session).await?;
    if old
        .as_ref()
        .is_some_and(|q| q.outcome.as_deref() == Some("accepted"))
    {
        return Ok(("locked", old));
    }
    let location = sqlx::query!(
    r#"SELECT l.tax_rate_thousandths,l.tax_method,l.preparation_minutes,l.time_zone,clock_timestamp() AS "now!"
    FROM location l JOIN restaurant r ON r.id=l.restaurant_id
    WHERE l.restaurant_id=$1 AND l.id=$2 AND l.status='active' AND r.status='active'"#,
    tx.restaurant_id(),tx.location_id()
    )
    .fetch_optional(tx.connection()).await?.ok_or(Error::Inactive)?;
    let hours = menu::hours(tx, location.now, &location.time_zone).await?;
    let day = menu::availability(&hours.occurrences, location.now, hours.local_date).business_day;
    let snapshot = price(
        tx,
        &cart.lines,
        day,
        location.tax_rate_thousandths,
        location.tax_method,
        location.preparation_minutes,
        max_quantity,
    )
    .await?;
    if old
        .as_ref()
        .is_some_and(|q| q.outcome.is_none() && q.snapshot == snapshot)
    {
        return Ok(("priced", old));
    }
    let base = old.as_ref().map_or(0, |q| q.revision);
    if cart.based_on != base {
        return Ok(("stale", old));
    }
    let revision = base
        .checked_add(1)
        .ok_or_else(|| sqlx::Error::Protocol("revision exhausted".into()))?;
    let id = store(tx, session, revision, &snapshot).await?;
    Ok((
        "priced",
        Some(Quote {
            id,
            revision,
            snapshot,
            outcome: None,
            reason: None,
        }),
    ))
}

impl Snapshot {
    pub(super) fn rebuild(&self) -> Vec<pricing::Line> {
        self.lines
            .iter()
            .map(|l| pricing::Line {
                item_id: l.item_id,
                quantity: l.quantity,
                option_ids: l.options.iter().map(|o| o.option_id).collect(),
            })
            .collect()
    }

    pub(super) fn changes(&self, next: &Self) -> Vec<&'static str> {
        let mut price = (
            self.subtotal,
            self.taxable,
            self.tax,
            self.total,
            self.rate,
            &self.method,
        ) != (
            next.subtotal,
            next.taxable,
            next.tax,
            next.total,
            next.rate,
            &next.method,
        );
        let mut contents = self.problems != next.problems || self.lines.len() != next.lines.len();
        for (a, b) in self.lines.iter().zip(&next.lines) {
            price |= (a.base_price_cents, a.unit_price_cents, a.total_cents)
                != (b.base_price_cents, b.unit_price_cents, b.total_cents);
            contents |= (
                a.item_id,
                a.quantity,
                &a.name,
                a.is_taxable,
                a.options.len(),
            ) != (
                b.item_id,
                b.quantity,
                &b.name,
                b.is_taxable,
                b.options.len(),
            );
            for (x, y) in a.options.iter().zip(&b.options) {
                price |= x.price_added_cents != y.price_added_cents;
                contents |= x.option_id != y.option_id || x.name != y.name;
            }
        }
        let mut changed = vec![];
        if price {
            changed.push("price")
        }
        if contents {
            changed.push("contents")
        }
        if self.minutes != next.minutes {
            changed.push("preparation_time")
        }
        changed
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in crate::ordering) fn sample() -> Snapshot {
        Snapshot {
            lines: vec![pricing::PricedLine {
                item_id: Uuid::nil(),
                name: "Example".into(),
                quantity: 1,
                base_price_cents: 100,
                is_taxable: true,
                options: vec![pricing::PricedOption {
                    option_id: Uuid::nil(),
                    name: "Choice".into(),
                    price_added_cents: 10,
                }],
                unit_price_cents: 110,
                total_cents: 110,
            }],
            subtotal: 110,
            taxable: 110,
            tax: 11,
            total: 121,
            rate: 10000,
            method: "subtotal_half_up".into(),
            minutes: 15,
            problems: json!([{"kind":"sold_out","line":0,"group_id":null,"option_id":null,"alternatives":[{"item_id":"example","name":"Other"}]}]),
        }
    }
    #[test]
    fn cart_equivalence_preserves_lines_but_normalizes_options() {
        let id = Uuid::nil();
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let menu = [menu::Category {
            id,
            name: String::new(),
            is_archived: false,
            items: vec![menu::Item {
                id,
                name: "Example".into(),
                description: String::new(),
                base_price_cents: 100,
                is_taxable: true,
                is_staff_needed: false,
                other_spoken_names: vec![],
                dietary_labels: vec![],
                sold_out_state: "available".into(),
                sold_out_business_date: None,
                is_archived: false,
                groups: vec![menu::Group {
                    id,
                    name: String::new(),
                    min_options: 0,
                    max_options: 2,
                    is_size: false,
                    options: [a, b]
                        .map(|id| menu::Choice {
                            id,
                            name: "Option".into(),
                            price_added_cents: 0,
                            size_price_cents: None,
                            is_archived: false,
                        })
                        .into(),
                }],
            }],
        }];
        let line = |quantity, option_ids| pricing::Line {
            item_id: id,
            quantity,
            option_ids,
        };
        let priced = |lines: &[pricing::Line]| {
            pricing::price(lines, &menu, chrono::NaiveDate::default(), 0, 50)
                .unwrap()
                .lines
        };
        let original = priced(&[line(1, vec![a, b]), line(2, vec![])]);
        assert_eq!(original, priced(&[line(1, vec![b, a]), line(2, vec![])]));
        assert_ne!(original, priced(&[line(2, vec![]), line(1, vec![a, b])]));
        assert_ne!(original, priced(&[line(1, vec![a]), line(2, vec![])]));
    }

    #[test]
    fn changes_classify_each_stored_difference() {
        let check = |word: &str, modify: fn(&mut Snapshot)| {
            let mut b = sample();
            modify(&mut b);
            assert_eq!(sample().changes(&b), [word]);
        };
        assert!(sample().changes(&sample()).is_empty());
        check("contents", |s| s.lines[0].item_id = Uuid::now_v7());
        check("contents", |s| s.lines[0].name = String::new());
        check("contents", |s| s.lines[0].quantity = 2);
        check("price", |s| s.lines[0].base_price_cents = 99);
        check("contents", |s| s.lines[0].is_taxable = false);
        check("contents", |s| {
            s.lines[0].options[0].option_id = Uuid::now_v7()
        });
        check("contents", |s| s.lines[0].options[0].name = String::new());
        check("price", |s| s.lines[0].options[0].price_added_cents = 11);
        check("price", |s| s.lines[0].unit_price_cents = 111);
        check("price", |s| s.lines[0].total_cents = 111);
        check("price", |s| s.subtotal = 109);
        check("price", |s| s.taxable = 0);
        check("price", |s| s.tax = 0);
        check("price", |s| s.total = 110);
        check("price", |s| s.rate = 0);
        check("price", |s| s.method = String::new());
        check("preparation_time", |s| s.minutes = 20);
        check("contents", |s| s.problems = json!([]));
        let mut b = sample();
        b.tax += 1;
        b.minutes += 1;
        b.lines[0].name.clear();
        assert_eq!(
            sample().changes(&b),
            ["price", "contents", "preparation_time"]
        );
    }
    #[test]
    fn equality_includes_the_entire_snapshot() {
        let original = sample();
        assert!(original == sample());
        let different = |mutate: fn(&mut Snapshot)| {
            let mut copy = sample();
            mutate(&mut copy);
            assert!(copy != original);
        };
        different(|s| s.lines[0].item_id = Uuid::now_v7());
        different(|s| s.lines[0].name = String::new());
        different(|s| s.lines[0].quantity = 2);
        different(|s| s.lines[0].base_price_cents = 99);
        different(|s| s.lines[0].is_taxable = false);
        different(|s| s.lines[0].options[0].option_id = Uuid::now_v7());
        different(|s| s.lines[0].options[0].name = String::new());
        different(|s| s.lines[0].options[0].price_added_cents = 11);
        different(|s| s.lines[0].unit_price_cents = 111);
        different(|s| s.lines[0].total_cents = 111);
        different(|s| s.subtotal = 109);
        different(|s| s.taxable = 0);
        different(|s| s.tax = 0);
        different(|s| s.total = 110);
        different(|s| s.rate = 0);
        different(|s| s.method = String::new());
        different(|s| s.minutes = 20);
        for key in ["kind", "line", "group_id", "option_id", "alternatives"] {
            let mut copy = sample();
            copy.problems[0][key] = json!("changed");
            assert!(copy != original);
        }
        for key in ["item_id", "name"] {
            let mut copy = sample();
            copy.problems[0]["alternatives"][0][key] = json!("changed");
            assert!(copy != original);
        }
    }
}
