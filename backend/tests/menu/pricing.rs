use super::{CopyDb, transaction, with_menu};
use chrono::NaiveDate;
use logicshades::{
    menu::{Category, Item, whole_menu},
    pricing::{
        Alternative, Error, Line, Priced,
        Problem::{self, *},
        price,
    },
};
use uuid::Uuid;

async fn read(copy: &CopyDb, code: &str) -> Vec<Category> {
    let mut tx = transaction(copy, code).await;
    whole_menu(&mut tx).await.unwrap()
}

fn item<'a>(menu: &'a [Category], name: &str) -> &'a Item {
    menu.iter()
        .flat_map(|c| &c.items)
        .find(|i| i.name == name)
        .unwrap()
}

fn line(menu: &[Category], name: &str, quantity: i64, options: &[&str]) -> Line {
    let i = item(menu, name);
    Line {
        item_id: i.id,
        quantity,
        option_ids: options
            .iter()
            .map(|name| {
                i.groups
                    .iter()
                    .flat_map(|g| &g.options)
                    .find(|o| o.name == *name)
                    .unwrap()
                    .id
            })
            .collect(),
    }
}

fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
}

fn checked(menu: &[Category], cart: &[Line], rate: i64, problems: &[Problem]) -> Priced {
    let p = price(cart, menu, day(), rate, 50).unwrap();
    assert_eq!(p.problems, problems);
    assert_eq!(p.lines.len(), cart.len());
    for (l, source) in p.lines.iter().zip(cart) {
        let i = item(menu, &l.name);
        assert_eq!(l.item_id, source.item_id);
        assert_eq!(l.item_id, i.id);
        assert_eq!(l.base_price_cents, i.base_price_cents);
        assert_eq!(l.is_taxable, i.is_taxable);
        assert_eq!(l.quantity, source.quantity);
        assert_eq!(l.options.len(), source.option_ids.len());
        for o in &l.options {
            assert!(source.option_ids.contains(&o.option_id));
            let choice = i
                .groups
                .iter()
                .flat_map(|g| &g.options)
                .find(|c| c.id == o.option_id)
                .unwrap();
            assert_eq!(o.name, choice.name);
            assert_eq!(o.price_added_cents, choice.price_added_cents);
        }
        assert_eq!(
            l.unit_price_cents,
            l.base_price_cents + l.options.iter().map(|o| o.price_added_cents).sum::<i64>()
        );
        assert_eq!(l.total_cents, l.unit_price_cents * l.quantity);
    }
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
    assert_eq!(p.total_cents, p.subtotal_cents + p.tax_cents);
    p
}

fn totals(p: &Priced, expected: [i64; 4]) {
    let actual = [
        p.subtotal_cents,
        p.taxable_subtotal_cents,
        p.tax_cents,
        p.total_cents,
    ];
    println!(
        "{:?} expected {expected:?} actual {actual:?}",
        p.lines
            .iter()
            .map(|l| (&l.name, l.quantity))
            .collect::<Vec<_>>()
    );
    assert_eq!(actual, expected);
}

fn alternatives(menu: &[Category]) -> Vec<Alternative> {
    vec![Alternative {
        item_id: item(menu, "Masala Dosa").id,
        name: "Masala Dosa".into(),
    }]
}
const FULL: &[&str] = &["Large", "Paneer", "Hot", "Extra sambar", "Ghee"];

#[tokio::test]
async fn unit_prices_and_snapshot_order() {
    let copy = with_menu().await;
    let cafe = read(&copy, "closed-cafe").await;
    let owl = read(&copy, "night-owl").await;
    let all = read(&copy, "all-hours").await;
    for (menu, rate, name, names, expected) in [
        (&cafe, 8000, "Masala Dosa", FULL, 1524),
        (
            &cafe,
            8000,
            "Masala Dosa",
            &["Regular", "Potato", "Mild"],
            899,
        ),
        (
            &cafe,
            8000,
            "Masala Dosa",
            &["Regular", "Paneer", "Mild"],
            1049,
        ),
        (
            &cafe,
            8000,
            "Masala Dosa",
            &["Large", "Potato", "Mild"],
            1199,
        ),
        (&cafe, 8000, "Mango Lassi", &["Large"], 549),
        (&cafe, 8000, "Plain Dosa", &[], 749),
        (&owl, 8250, "Vegetable Biryani", &["Large"], 1399),
        (&owl, 8250, "Vegetable Biryani", &["Regular"], 1099),
        (&all, 9375, "Idli", &["Tomato"], 549),
        (&all, 9375, "Vada", &["Tomato"], 449),
    ] {
        let problems = if name == "Plain Dosa" {
            vec![SoldOut {
                line: 0,
                alternatives: alternatives(menu),
            }]
        } else {
            vec![]
        };
        let mut input = line(menu, name, 1, names);
        let p = checked(menu, std::slice::from_ref(&input), rate, &problems);
        let l = &p.lines[0];
        println!(
            "{name} {names:?} expected {expected} actual {}",
            l.unit_price_cents
        );
        assert_eq!(l.unit_price_cents, expected);
        assert_eq!(
            l.options
                .iter()
                .map(|o| o.name.as_str())
                .collect::<Vec<_>>(),
            names
        );
        input.option_ids.reverse();
        assert_eq!(checked(menu, &[input], rate, &problems), p);
    }
}

#[tokio::test]
async fn tax_and_totals() {
    let copy = with_menu().await;
    let cafe = read(&copy, "closed-cafe").await;
    let owl = read(&copy, "night-owl").await;
    let all = read(&copy, "all-hours").await;
    let plain = |name, q| line(&all, name, q, &[]);
    let full = line(&cafe, "Masala Dosa", 1, FULL);
    let coffee = |q| plain("Filter Coffee", q);
    for (menu, rate, cart, expected) in [
        (&cafe, 8000, vec![full.clone()], [1524, 1524, 122, 1646]),
        (
            &cafe,
            8000,
            vec![
                line(&cafe, "Masala Dosa", 2, &["Regular", "Paneer", "Mild"]),
                line(&cafe, "Mango Lassi", 1, &["Large"]),
            ],
            [2647, 2647, 212, 2859],
        ),
        (
            &all,
            9375,
            vec![plain("Bottled Water", 3)],
            [450, 0, 0, 450],
        ),
        (
            &all,
            9375,
            vec![
                line(&all, "Idli", 2, &["Tomato"]),
                plain("Bottled Water", 1),
            ],
            [1248, 1098, 103, 1351],
        ),
        (
            &all,
            9375,
            vec![plain("Idli", 1), plain("Bottled Water", 1)],
            [649, 499, 47, 696],
        ),
        (
            &owl,
            8250,
            vec![
                line(&owl, "Vegetable Biryani", 1, &["Large"]),
                line(&owl, "Kulfi", 1, &[]),
            ],
            [1748, 1748, 144, 1892],
        ),
        (&cafe, 0, vec![full], [1524, 1524, 0, 1524]),
        (
            &all,
            9375,
            vec![plain("Palak Paneer", 1), plain("Salt Lassi", 1)],
            [1648, 1648, 155, 1803],
        ),
        (
            &all,
            9375,
            vec![plain("Chana Masala", 1), plain("Lemon Rice", 1)],
            [1698, 1698, 159, 1857],
        ),
        (&all, 9375, vec![coffee(2)], [698, 698, 65, 763]),
        (&all, 9375, vec![coffee(1), coffee(1)], [698, 698, 65, 763]),
        (&all, 9375, vec![plain("Vada", 2)], [798, 798, 75, 873]),
        (&all, 9375, vec![coffee(3)], [1047, 1047, 98, 1145]),
        (&all, 9375, vec![coffee(50)], [17450, 17450, 1636, 19086]),
        (&all, 9375, vec![coffee(51)], [17799, 17799, 1669, 19468]),
        (
            &all,
            9375,
            vec![coffee(30), coffee(30)],
            [20940, 20940, 1963, 22903],
        ),
    ] {
        let problems = if cart[0].quantity == 51 {
            vec![Quantity { line: 0 }]
        } else {
            vec![]
        };
        totals(&checked(menu, &cart, rate, &problems), expected);
    }
}

#[tokio::test]
async fn provisional_amounts() {
    let copy = with_menu().await;
    let cafe = read(&copy, "closed-cafe").await;
    let owl = read(&copy, "night-owl").await;
    let all = read(&copy, "all-hours").await;
    let group = |menu: &[Category], name: &str, g: &str| {
        item(menu, name)
            .groups
            .iter()
            .find(|x| x.name == g)
            .unwrap()
            .id
    };
    let size = group(&cafe, "Masala Dosa", "Size");
    let option = |name, choice| line(&cafe, name, 1, &[choice]).option_ids[0];
    let unavailable = || Unavailable {
        line: 0,
        alternatives: alternatives(&cafe),
    };
    let dosa = |names: &[&str]| line(&cafe, "Masala Dosa", 1, names);
    for (menu, rate, input, problem, expected) in [
        (
            &cafe,
            8000,
            dosa(&["Potato", "Mild"]),
            ChoiceRequired {
                line: 0,
                group_id: size,
            },
            [899, 899, 72, 971],
        ),
        (
            &cafe,
            8000,
            dosa(&["Regular", "Large", "Potato", "Mild"]),
            TooManyOptions {
                line: 0,
                group_id: size,
            },
            [1199, 1199, 96, 1295],
        ),
        (
            &cafe,
            8000,
            dosa(&["Family", "Potato", "Mild"]),
            OptionUnavailable {
                line: 0,
                group_id: size,
                option_id: option("Masala Dosa", "Family"),
            },
            [1599, 1599, 128, 1727],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Masala Chai", 1, &["Jaggery"]),
            OptionUnavailable {
                line: 0,
                group_id: group(&cafe, "Masala Chai", "Sweetener"),
                option_id: option("Masala Chai", "Jaggery"),
            },
            [274, 274, 22, 296],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Mini Dosa", 1, &[]),
            unavailable(),
            [499, 499, 40, 539],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Mini Dosa", 1, &["Single"]),
            unavailable(),
            [499, 499, 40, 539],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Rava Dosa", 1, &[]),
            unavailable(),
            [949, 949, 76, 1025],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Paper Dosa", 1, &[]),
            unavailable(),
            [799, 799, 64, 863],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Pumpkin Halwa", 1, &[]),
            Unavailable {
                line: 0,
                alternatives: vec![],
            },
            [599, 599, 48, 647],
        ),
        (
            &cafe,
            8000,
            line(&cafe, "Plain Dosa", 1, &[]),
            SoldOut {
                line: 0,
                alternatives: alternatives(&cafe),
            },
            [749, 749, 60, 809],
        ),
        (
            &owl,
            8250,
            line(&owl, "Vegetable Biryani", 1, &[]),
            ChoiceRequired {
                line: 0,
                group_id: group(&owl, "Vegetable Biryani", "Portion"),
            },
            [999, 999, 82, 1081],
        ),
        (
            &all,
            9375,
            line(&all, "Wedding Tea", 1, &[]),
            NeedsStaff { line: 0 },
            [249, 249, 23, 272],
        ),
    ] {
        let p = checked(menu, &[input], rate, &[problem]);
        assert_eq!(p.lines[0].total_cents, expected[0]);
        totals(&p, expected);
    }
    let cart = [
        line(&cafe, "Plain Dosa", 2, &[]),
        line(&cafe, "Mini Dosa", 1, &["Double"]),
        dosa(FULL),
    ];
    let problems = [
        SoldOut {
            line: 0,
            alternatives: alternatives(&cafe),
        },
        Unavailable {
            line: 1,
            alternatives: alternatives(&cafe),
        },
    ];
    totals(
        &checked(&cafe, &cart, 8000, &problems),
        [3721, 3721, 298, 4019],
    );
}

#[tokio::test]
async fn malformed_and_foreign_identifiers() {
    let copy = with_menu().await;
    let cafe = read(&copy, "closed-cafe").await;
    let all = read(&copy, "all-hours").await;
    let annex = read(&copy, "annex").await;
    let appam = line(&annex, "Appam", 1, &[]);
    let mut wrong = line(&cafe, "Masala Dosa", 1, &["Potato"]);
    wrong
        .option_ids
        .push(line(&cafe, "Mango Lassi", 1, &["Small"]).option_ids[0]);
    for (menu, input, field, reason) in [
        (&cafe, appam.clone(), "item_id", "unknown"),
        (&all, appam, "item_id", "unknown"),
        (&cafe, line(&all, "Idli", 1, &[]), "item_id", "unknown"),
        (
            &cafe,
            Line {
                item_id: Uuid::nil(),
                quantity: 1,
                option_ids: vec![],
            },
            "item_id",
            "unknown",
        ),
        (&cafe, wrong, "option_ids[1]", "unknown"),
        (
            &cafe,
            line(&cafe, "Masala Dosa", 1, &["Ghee", "Ghee"]),
            "option_ids[1]",
            "repeated",
        ),
        (
            &cafe,
            line(&cafe, "Masala Dosa", 0, &[]),
            "quantity",
            "below_one",
        ),
    ] {
        let actual = price(&[input], menu, day(), 8000, 50);
        println!("expected lines[0].{field} {reason} actual {actual:?}");
        assert_eq!(
            actual,
            Err(Error::Malformed {
                field: format!("lines[0].{field}"),
                reason
            })
        );
    }
}
