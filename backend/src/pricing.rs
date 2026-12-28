#![deny(
    clippy::arithmetic_side_effects,
    clippy::float_arithmetic,
    clippy::as_conversions,
    clippy::default_numeric_fallback
)]

// Clippy's disallowed-types setting would apply to the whole package.
// Keep explicit float types and literal suffixes out of this file, too.
#[cfg(clippy)]
const _: () = {
    let mut source = include_bytes!("pricing.rs").as_slice();
    while let [first, rest @ ..] = source {
        if *first == b'f' && matches!(rest, [b'3', b'2', ..] | [b'6', b'4', ..]) {
            panic!("floating-point types are forbidden in pricing");
        }
        source = rest;
    }
};

use crate::menu::{self, Category, Item};
use chrono::NaiveDate;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Line {
    pub item_id: Uuid,
    pub quantity: i64,
    pub option_ids: Vec<Uuid>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Priced {
    pub lines: Vec<PricedLine>,
    pub subtotal_cents: i64,
    pub taxable_subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub problems: Vec<Problem>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PricedLine {
    pub item_id: Uuid,
    pub name: String,
    pub quantity: i64,
    pub base_price_cents: i64,
    pub is_taxable: bool,
    pub options: Vec<PricedOption>,
    pub unit_price_cents: i64,
    pub total_cents: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PricedOption {
    pub option_id: Uuid,
    pub name: String,
    pub price_added_cents: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Alternative {
    pub item_id: Uuid,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    Unavailable {
        line: usize,
        alternatives: Vec<Alternative>,
    },
    SoldOut {
        line: usize,
        alternatives: Vec<Alternative>,
    },
    OptionUnavailable {
        line: usize,
        group_id: Uuid,
        option_id: Uuid,
    },
    ChoiceRequired {
        line: usize,
        group_id: Uuid,
    },
    TooManyOptions {
        line: usize,
        group_id: Uuid,
    },
    Quantity {
        line: usize,
    },
    NeedsStaff {
        line: usize,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Malformed { field: String, reason: &'static str },
    CannotPrice { reason: &'static str },
}

const INVALID: Error = Error::CannotPrice {
    reason: "invalid_input",
};
const OVERFLOW: Error = Error::CannotPrice { reason: "overflow" };

struct Selection<'a> {
    category: &'a Category,
    item: &'a Item,
    quantity: i64,
    chosen: HashSet<Uuid>,
}

fn resolve<'a>(line: usize, input: &Line, menu: &'a [Category]) -> Result<Selection<'a>, Error> {
    let malformed = |field: &str, reason| Error::Malformed {
        field: format!("lines[{line}].{field}"),
        reason,
    };
    if input.quantity < 1 {
        return Err(malformed("quantity", "below_one"));
    }
    let (category, item) = menu
        .iter()
        .find_map(|c| {
            c.items
                .iter()
                .find(|i| i.id == input.item_id)
                .map(|i| (c, i))
        })
        .ok_or_else(|| malformed("item_id", "unknown"))?;

    // Membership takes precedence over repetitions within this line.
    let mut chosen = HashSet::new();
    let mut repeated = None;
    for (j, id) in input.option_ids.iter().enumerate() {
        if !item
            .groups
            .iter()
            .any(|g| g.options.iter().any(|o| o.id == *id))
        {
            return Err(malformed(&format!("option_ids[{j}]"), "unknown"));
        }
        if !chosen.insert(*id) {
            repeated.get_or_insert(j);
        }
    }
    if let Some(j) = repeated {
        return Err(malformed(&format!("option_ids[{j}]"), "repeated"));
    }
    Ok(Selection {
        category,
        item,
        quantity: input.quantity,
        chosen,
    })
}

fn sold_out(item: &Item, day: NaiveDate) -> bool {
    menu::sold_out(&item.sold_out_state, item.sold_out_business_date, day)
}

impl Selection<'_> {
    fn alternatives(&self, day: NaiveDate) -> Vec<Alternative> {
        self.category
            .items
            .iter()
            .filter(|i| {
                i.id != self.item.id
                    && menu::orderable(self.category, i)
                    && !sold_out(i, day)
                    && !i.is_staff_needed
            })
            .take(3)
            .map(|i| Alternative {
                item_id: i.id,
                name: i.name.clone(),
            })
            .collect()
    }

    fn problems(&self, line: usize, day: NaiveDate, max_quantity: i64, out: &mut Vec<Problem>) {
        use Problem::*;
        if !menu::orderable(self.category, self.item) {
            out.push(Unavailable {
                line,
                alternatives: self.alternatives(day),
            });
            return;
        }
        if sold_out(self.item, day) {
            out.push(SoldOut {
                line,
                alternatives: self.alternatives(day),
            });
            return;
        }
        for group in &self.item.groups {
            let group_id = group.id;
            let selected = group.options.iter().filter(|o| self.chosen.contains(&o.id));
            for option in selected.clone().filter(|o| o.is_archived) {
                out.push(OptionUnavailable {
                    line,
                    group_id,
                    option_id: option.id,
                });
            }
            match i32::try_from(selected.count()) {
                Ok(n) if n < group.min_options => out.push(ChoiceRequired { line, group_id }),
                Ok(n) if n <= group.max_options => {}
                _ => out.push(TooManyOptions { line, group_id }),
            }
        }
        if self.quantity > max_quantity {
            out.push(Quantity { line });
        }
        if self.item.is_staff_needed {
            out.push(NeedsStaff { line });
        }
    }

    // Even unavailable lines retain the exact selection and quantity.
    fn snapshot(&self) -> Result<PricedLine, Error> {
        let item = self.item;
        let mut unit = item.base_price_cents;
        if unit < 0 {
            return Err(INVALID);
        }
        let mut options = Vec::new();
        for option in item
            .groups
            .iter()
            .flat_map(|g| &g.options)
            .filter(|o| self.chosen.contains(&o.id))
        {
            let addition = option.price_added_cents;
            if addition < 0 {
                return Err(INVALID);
            }
            unit = unit.checked_add(addition).ok_or(OVERFLOW)?;
            options.push(PricedOption {
                option_id: option.id,
                name: option.name.clone(),
                price_added_cents: addition,
            });
        }
        Ok(PricedLine {
            item_id: item.id,
            name: item.name.clone(),
            quantity: self.quantity,
            base_price_cents: item.base_price_cents,
            is_taxable: item.is_taxable,
            options,
            unit_price_cents: unit,
            total_cents: unit.checked_mul(self.quantity).ok_or(OVERFLOW)?,
        })
    }
}

/// Price the supplied location's cart in cents. The rate is in thousandths of a percent.
pub fn price(
    cart: &[Line],
    menu: &[Category],
    day: NaiveDate,
    rate: i64,
    max_quantity: i64,
) -> Result<Priced, Error> {
    // Refuse the first malformed line before doing any arithmetic.
    let selections = cart
        .iter()
        .enumerate()
        .map(|(i, input)| resolve(i, input, menu))
        .collect::<Result<Vec<_>, _>>()?;
    if rate < 0 || max_quantity < 1 {
        return Err(INVALID);
    }

    let mut lines = Vec::with_capacity(cart.len());
    let mut problems = Vec::new();
    let mut subtotal_cents = 0_i64;
    let mut taxable_subtotal_cents = 0_i64;
    for (index, selection) in selections.iter().enumerate() {
        selection.problems(index, day, max_quantity, &mut problems);
        let line = selection.snapshot()?;
        if line.is_taxable {
            taxable_subtotal_cents = taxable_subtotal_cents
                .checked_add(line.total_cents)
                .ok_or(OVERFLOW)?;
        }
        subtotal_cents = subtotal_cents
            .checked_add(line.total_cents)
            .ok_or(OVERFLOW)?;
        lines.push(line);
    }
    let tax_cents = taxable_subtotal_cents
        .checked_mul(rate)
        .and_then(|n| n.checked_add(50_000))
        .ok_or(OVERFLOW)?
        / 100_000;
    let total_cents = subtotal_cents.checked_add(tax_cents).ok_or(OVERFLOW)?;
    Ok(Priced {
        lines,
        subtotal_cents,
        taxable_subtotal_cents,
        tax_cents,
        total_cents,
        problems,
    })
}

#[cfg(test)]
mod tests {
    use super::{Problem::*, *};
    use crate::menu::{Choice, Group};

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn line(item: u128, quantity: i64, options: &[u128]) -> Line {
        Line {
            item_id: id(item),
            quantity,
            option_ids: options.iter().copied().map(id).collect(),
        }
    }

    fn menu(items: Vec<Item>) -> [Category; 1] {
        [Category {
            id: id(100),
            name: "Hot".into(),
            is_archived: false,
            items,
        }]
    }

    fn item(n: u128, base: i64) -> Item {
        Item {
            id: id(n),
            name: format!("Item {n}"),
            description: String::new(),
            base_price_cents: base,
            is_taxable: true,
            is_staff_needed: false,
            other_spoken_names: vec![],
            dietary_labels: vec![],
            sold_out_state: "available".into(),
            sold_out_business_date: None,
            is_archived: false,
            groups: vec![],
        }
    }

    fn group(n: u128, min: i32, max: i32, options: &[(u128, i64, bool)]) -> Group {
        Group {
            id: id(n),
            name: format!("Group {n}"),
            min_options: min,
            max_options: max,
            is_size: false,
            options: options
                .iter()
                .map(|&(key, addition, archived)| Choice {
                    id: id(key),
                    name: format!("Option {key}"),
                    price_added_cents: addition,
                    size_price_cents: None,
                    is_archived: archived,
                })
                .collect(),
        }
    }

    fn checked(cart: &[Line], menu: &[Category], date: NaiveDate, rate: i64) -> Priced {
        checked_with_limit(cart, menu, date, rate, 50)
    }

    fn checked_with_limit(
        cart: &[Line],
        menu: &[Category],
        date: NaiveDate,
        rate: i64,
        limit: i64,
    ) -> Priced {
        let p = price(cart, menu, date, rate, limit).unwrap();
        assert_eq!(p.lines.len(), cart.len());
        assert_eq!(
            p.subtotal_cents,
            p.lines.iter().map(|l| l.total_cents).sum::<i64>()
        );
        assert_eq!(
            p.taxable_subtotal_cents,
            p.lines
                .iter()
                .filter(|l| l.is_taxable)
                .map(|l| l.total_cents)
                .sum::<i64>()
        );
        assert_eq!(
            p.subtotal_cents.checked_add(p.tax_cents),
            Some(p.total_cents)
        );
        for (source, l) in cart.iter().zip(&p.lines) {
            assert_eq!((l.item_id, l.quantity), (source.item_id, source.quantity));
            assert_eq!(l.options.len(), source.option_ids.len());
            assert_eq!(
                l.base_price_cents
                    .checked_add(l.options.iter().map(|o| o.price_added_cents).sum::<i64>()),
                Some(l.unit_price_cents)
            );
            assert_eq!(
                l.unit_price_cents.checked_mul(l.quantity),
                Some(l.total_cents)
            );
        }
        p
    }

    fn amounts(p: &Priced, expected: [i64; 4]) {
        let actual = [
            p.subtotal_cents,
            p.taxable_subtotal_cents,
            p.tax_cents,
            p.total_cents,
        ];
        println!("expected {expected:?} actual {actual:?}");
        assert_eq!(actual, expected);
    }

    #[test]
    fn empty_cart() {
        for rate in [0, 9375] {
            let p = checked(&[], &[], day(), rate);
            assert!(p.lines.is_empty() && p.problems.is_empty());
            amounts(&p, [0, 0, 0, 0]);
        }
    }

    #[test]
    fn half_up_boundaries_and_zero_rate() {
        for (base, rate, tax, total) in [
            (1647, 9375, 154, 1801),
            (1648, 9375, 155, 1803),
            (1649, 9375, 155, 1804),
            (47, 9375, 4, 51),
            (48, 9375, 5, 53),
            (49, 9375, 5, 54),
            (48, 0, 0, 48),
        ] {
            let p = checked(&[line(1, 1, &[])], &menu(vec![item(1, base)]), day(), rate);
            amounts(&p, [base, base, tax, total]);
            assert!(p.problems.is_empty());
        }
    }

    #[test]
    fn option_follows_item_tax_and_zero_is_valid() {
        let mut free = item(1, 0);
        free.groups.push(group(10, 1, 1, &[(11, 0, false)]));
        let mut exempt = item(2, 150);
        exempt.is_taxable = false;
        exempt.groups.push(group(20, 1, 1, &[(21, 50, false)]));
        let m = menu(vec![free, exempt, item(3, 48)]);
        for (cart, expected) in [
            (vec![line(1, 1, &[11])], [0, 0, 0, 0]),
            (vec![line(2, 1, &[21])], [200, 0, 0, 200]),
            (vec![line(2, 1, &[21]), line(3, 1, &[])], [248, 48, 5, 253]),
        ] {
            let p = checked(&cart, &m, day(), 9375);
            assert!(p.problems.is_empty());
            amounts(&p, expected);
        }
    }

    #[test]
    fn quantity_is_per_line() {
        let m = menu(vec![item(1, 349)]);
        let limited = checked_with_limit(&[line(1, 2, &[])], &m, day(), 9375, 1);
        amounts(&limited, [698, 698, 65, 763]);
        assert_eq!(limited.problems, [Quantity { line: 0 }]);
        for (cart, expected, problems) in [
            (vec![line(1, 50, &[])], [17450, 17450, 1636, 19086], vec![]),
            (
                vec![line(1, 51, &[])],
                [17799, 17799, 1669, 19468],
                vec![Quantity { line: 0 }],
            ),
            (
                vec![line(1, 30, &[]), line(1, 30, &[])],
                [20940, 20940, 1963, 22903],
                vec![],
            ),
        ] {
            let p = checked(&cart, &m, day(), 9375);
            amounts(&p, expected);
            assert_eq!(p.problems, problems);
        }
    }

    #[test]
    fn problems_and_options_follow_menu_then_line_order() {
        let mut first = item(1, 10);
        first.groups = vec![
            group(20, 1, 1, &[(23, 2, true), (21, 1, true), (22, 0, false)]),
            group(10, 1, 1, &[(11, 3, false)]),
        ];
        let mut m = menu(vec![first, item(2, 100)]);
        let valid = [line(1, 1, &[11, 22])];
        assert!(checked(&valid, &m, day(), 0).problems.is_empty());
        assert_eq!(
            checked(&[line(1, 1, &[23, 11])], &m, day(), 0).problems,
            [OptionUnavailable {
                line: 0,
                group_id: id(20),
                option_id: id(23)
            }]
        );
        m[0].items[0].is_staff_needed = true;
        assert_eq!(
            checked(&valid, &m, day(), 0).problems,
            [NeedsStaff { line: 0 }]
        );
        let cart = [line(1, 51, &[21, 23]), line(2, 52, &[])];
        let p = checked(&cart, &m, day(), 8000);
        assert_eq!(
            p.problems,
            [
                OptionUnavailable {
                    line: 0,
                    group_id: id(20),
                    option_id: id(23)
                },
                OptionUnavailable {
                    line: 0,
                    group_id: id(20),
                    option_id: id(21)
                },
                TooManyOptions {
                    line: 0,
                    group_id: id(20)
                },
                ChoiceRequired {
                    line: 0,
                    group_id: id(10)
                },
                Quantity { line: 0 },
                NeedsStaff { line: 0 },
                Quantity { line: 1 }
            ]
        );
        amounts(&p, [5863, 5863, 469, 6332]);
        assert_eq!(p, checked(&cart, &m, day(), 8000));
        assert_eq!(
            p,
            checked(&[line(1, 51, &[23, 21]), line(2, 52, &[])], &m, day(), 8000)
        );
        assert_eq!(
            p.lines[0]
                .options
                .iter()
                .map(|o| o.option_id)
                .collect::<Vec<_>>(),
            [id(23), id(21)]
        );
    }

    #[test]
    fn unavailable_precedes_sold_out_and_suppresses_group_problems() {
        let mut i = item(1, 10);
        i.groups
            .push(group(10, 2, 2, &[(11, 2, false), (12, 3, true)]));
        i.sold_out_state = "until_restored".into();
        i.is_staff_needed = true;
        let mut m = menu(vec![i]);
        for options in [vec![], vec![12]] {
            let p = checked(&[line(1, 51, &options)], &m, day(), 0);
            assert_eq!(
                p.problems,
                [Unavailable {
                    line: 0,
                    alternatives: vec![]
                }]
            );
        }
        m[0].items[0].groups[0].options[1].is_archived = false;
        let cart = [line(1, 51, &[])];
        for date in [day(), day().succ_opt().unwrap()] {
            assert_eq!(
                checked(&cart, &m, date, 0).problems,
                [SoldOut {
                    line: 0,
                    alternatives: vec![]
                }]
            );
        }
        m[0].items[0].sold_out_state = "available".into();
        assert_eq!(
            checked(&cart, &m, day(), 0).problems,
            [
                ChoiceRequired {
                    line: 0,
                    group_id: id(10)
                },
                Quantity { line: 0 },
                NeedsStaff { line: 0 }
            ]
        );
    }

    #[test]
    fn business_day_and_ordered_alternatives() {
        let mut m = menu(
            [1, 2, 3, 4, 5, 9, 8, 7, 6]
                .into_iter()
                .map(|n| item(n, 10))
                .collect(),
        );
        let items = &mut m[0].items;
        for i in &mut items[..2] {
            i.sold_out_state = "business_day".into();
            i.sold_out_business_date = Some(day());
        }
        items[2].is_archived = true;
        items[3].is_staff_needed = true;
        items[4].groups.push(group(10, 1, 1, &[(11, 0, true)]));
        let alternatives = || {
            [9, 8, 7]
                .into_iter()
                .map(|n| Alternative {
                    item_id: id(n),
                    name: format!("Item {n}"),
                })
                .collect()
        };
        let cart = [line(1, 1, &[])];
        assert_eq!(
            checked(&cart, &m, day(), 0).problems,
            [SoldOut {
                line: 0,
                alternatives: alternatives()
            }]
        );
        assert!(
            checked(&cart, &m, day().succ_opt().unwrap(), 0)
                .problems
                .is_empty()
        );
        m[0].items[0].is_archived = true;
        assert_eq!(
            checked(&cart, &m, day(), 0).problems,
            [Unavailable {
                line: 0,
                alternatives: alternatives()
            }]
        );
        m[0].items[0].is_archived = false;
        m[0].is_archived = true;
        assert_eq!(
            checked(&cart, &m, day(), 0).problems,
            [Unavailable {
                line: 0,
                alternatives: vec![]
            }]
        );
    }

    #[test]
    fn malformed_before_amounts_and_in_table_order() {
        let mut i = item(1, i64::MAX);
        i.groups.push(group(10, 0, 1, &[(11, 1, false)]));
        let m = menu(vec![i]);
        for (bad, field, reason) in [
            (line(9, 0, &[90]), "quantity", "below_one"),
            (line(1, -3, &[]), "quantity", "below_one"),
            (line(9, 1, &[90]), "item_id", "unknown"),
            (line(1, 1, &[90]), "option_ids[0]", "unknown"),
            (line(1, 1, &[11, 11, 90]), "option_ids[2]", "unknown"),
            (line(1, 1, &[11, 11, 11]), "option_ids[1]", "repeated"),
        ] {
            let cart = [line(1, 2, &[]), bad, line(1, 0, &[])];
            assert_eq!(
                price(&cart, &m, day(), -1, 0),
                Err(Error::Malformed {
                    field: format!("lines[1].{field}"),
                    reason
                })
            );
        }
    }

    #[test]
    fn invalid_inputs_only_on_used_prices() {
        let mut i = item(1, 1);
        i.groups.push(group(10, 0, 1, &[(11, -1, false)]));
        let m = menu(vec![i, item(2, -1)]);
        for (input, rate, max) in [
            (line(1, 1, &[]), -1, 50),
            (line(1, 1, &[]), 0, 0),
            (line(1, 1, &[]), 0, -1),
            (line(2, 1, &[]), 0, 50),
            (line(1, 1, &[11]), 0, 50),
        ] {
            assert_eq!(
                price(&[input], &m, day(), rate, max),
                Err(Error::CannotPrice {
                    reason: "invalid_input"
                })
            );
        }
        amounts(&checked(&[line(1, 1, &[])], &m, day(), 0), [1, 1, 0, 1]);
    }

    #[test]
    fn overflow_is_a_value_at_each_step() {
        let mut huge = item(1, i64::MAX);
        huge.groups.push(group(10, 0, 1, &[(11, 1, false)]));
        let mut exempt = item(2, i64::MAX);
        exempt.is_taxable = false;
        let mut almost = item(3, i64::MAX - 1);
        almost.is_taxable = false;
        let m = menu(vec![huge, exempt, almost, item(4, 1)]);
        for (step, cart, rate) in [
            ("unit", vec![line(1, 1, &[11])], 0),
            ("line", vec![line(1, 2, &[])], 0),
            ("subtotal", vec![line(2, 1, &[]), line(4, 1, &[])], 0),
            ("taxable", vec![line(1, 1, &[]), line(4, 1, &[])], 0),
            ("product", vec![line(1, 1, &[])], 2),
            ("rounding", vec![line(1, 1, &[])], 1),
            ("total", vec![line(3, 1, &[]), line(4, 1, &[])], 50000),
        ] {
            let actual = price(&cart, &m, day(), rate, 50);
            println!("{step} {actual:?}");
            assert_eq!(
                actual,
                Err(Error::CannotPrice { reason: "overflow" }),
                "{step}"
            );
        }
        amounts(
            &checked(&[line(1, 1, &[])], &m, day(), 0),
            [i64::MAX, i64::MAX, 0, i64::MAX],
        );
    }
}
