//! Validate in contract order. Only known paths can leave this module in a rejection.
use super::{Field, ordering::money};
use crate::{
    ordering::{
        cart::{Cart, Quote},
        details::{self, Change, Details},
    },
    pricing::Line,
};
use axum::http::{HeaderMap, header};
use serde_json::{Map, Value, json};
use uuid::Uuid;

pub(super) enum Request {
    Cart(Cart),
    Details(Change),
    Confirm(i32, i32),
}

type Object = Map<String, Value>;

fn error(path: &str, reason: &str) -> Field {
    Field {
        field: path.into(),
        problem: reason.into(),
    }
}
fn required<'a>(o: &'a Object, key: &str, path: &str) -> Result<&'a Value, Field> {
    o.get(key).ok_or_else(|| error(path, "missing"))
}
fn version(o: &Object, key: &str) -> Result<i32, Field> {
    required(o, key, key)?
        .as_u64()
        .and_then(|v| i32::try_from(v).ok())
        .ok_or_else(|| error(key, "invalid"))
}
fn known(o: &Object, keys: &[&str], path: &str) -> Result<(), Field> {
    if o.keys().any(|k| !keys.contains(&k.as_str())) {
        return Err(error(path, "unknown_field"));
    }
    Ok(())
}
fn identifier(v: &Value, path: &str) -> Result<Uuid, Field> {
    let invalid = || error(path, "invalid");
    let text = v.as_str().ok_or_else(invalid)?;
    if text.len() != 36
        || text.bytes().enumerate().any(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b != b'-'
            } else {
                !matches!(b,b'0'..=b'9'|b'a'..=b'f')
            }
        })
    {
        return Err(invalid());
    }
    Uuid::parse_str(text).map_err(|_| invalid())
}

fn line(i: usize, value: &Value) -> Result<Line, Field> {
    let path = format!("lines[{i}]");
    let o = value.as_object().ok_or_else(|| error(&path, "invalid"))?;
    let item = format!("{path}.item_id");
    let item_id = identifier(required(o, "item_id", &item)?, &item)?;
    let qty = format!("{path}.quantity");
    let quantity = required(o, "quantity", &qty)?
        .as_i64()
        .filter(|&q| q <= 9999)
        .ok_or_else(|| error(&qty, "invalid"))?;
    let options = format!("{path}.option_ids");
    let ids = required(o, "option_ids", &options)?
        .as_array()
        .ok_or_else(|| error(&options, "invalid"))?;
    let option_ids = ids
        .iter()
        .enumerate()
        .map(|(j, v)| identifier(v, &format!("{options}[{j}]")))
        .collect::<Result<_, _>>()?;
    known(o, &["item_id", "quantity", "option_ids"], &path)?;
    Ok(Line {
        item_id,
        quantity,
        option_ids,
    })
}

fn change(o: &Object) -> Result<Change, Field> {
    let version = version(o, "details_version")?;
    let text = |key: &str| {
        o.get(key)
            .map(|v| v.as_str().ok_or_else(|| error(key, "invalid")))
            .transpose()
    };
    let name = text("pickup_name")?
        .map(details::name)
        .transpose()
        .map_err(|why| error("pickup_name", why))?;
    let number = text("contact_number")?
        .map(|s| details::number(s).ok_or_else(|| error("contact_number", "invalid")))
        .transpose()?;
    let allergy = match text("allergy_answer")? {
        Some(v @ ("no" | "yes" | "uncertain")) => Some(v.to_owned()),
        None => None,
        _ => return Err(error("allergy_answer", "invalid")),
    };
    let texts = o
        .get("wants_texts")
        .map(|v| v.as_bool().ok_or_else(|| error("wants_texts", "invalid")))
        .transpose()?;
    known(
        o,
        &[
            "details_version",
            "pickup_name",
            "contact_number",
            "allergy_answer",
            "wants_texts",
        ],
        "body",
    )?;
    Ok(Change {
        version,
        name,
        number,
        allergy,
        texts,
    })
}

pub(super) fn confirmation(headers: &HeaderMap, bytes: &[u8]) -> Result<Request, Field> {
    let o = object(headers, bytes)?;
    let revision = version(&o, "revision")?;
    if revision == 0 {
        return Err(error("revision", "invalid"));
    }
    let details = version(&o, "details_version")?;
    known(&o, &["revision", "details_version"], "body")?;
    Ok(Request::Confirm(revision, details))
}

fn object(headers: &HeaderMap, bytes: &[u8]) -> Result<Object, Field> {
    let mut types = headers.get_all(header::CONTENT_TYPE).iter();
    let is_json = types.next().is_some_and(|v| {
        v.as_bytes()
            .split(|b| *b == b';')
            .next()
            .is_some_and(|s| s.trim_ascii().eq_ignore_ascii_case(b"application/json"))
    });
    if !is_json || types.next().is_some() {
        return Err(error("body", "unreadable"));
    }
    let o: Object = serde_json::from_slice(bytes).map_err(|_| error("body", "unreadable"))?;
    Ok(o)
}

pub(super) fn parse(
    headers: &HeaderMap,
    bytes: &[u8],
    cart: bool,
    max: usize,
) -> Result<Request, Field> {
    let o = object(headers, bytes)?;
    if !cart {
        return change(&o).map(Request::Details);
    }
    let based_on = version(&o, "based_on_revision")?;
    let values = required(&o, "lines", "lines")?
        .as_array()
        .ok_or_else(|| error("lines", "invalid"))?;
    if values.len() > max {
        return Err(error("lines", "too_many"));
    }
    let lines = values
        .iter()
        .enumerate()
        .map(|(i, v)| line(i, v))
        .collect::<Result<_, _>>()?;
    known(&o, &["based_on_revision", "lines"], "body")?;
    Ok(Request::Cart(Cart { based_on, lines }))
}

pub(super) fn details(d: &Details) -> Value {
    json!({"details_version":d.details_version,"pickup_name":d.pickup_name,"contact_number_last_four":d.last_four(),"allergy_answer":d.allergy_answer,"wants_texts":d.wants_texts})
}

pub(super) fn quote(q: Option<Quote>) -> (Value, Value) {
    let Some(q) = q else {
        return (Value::Null, json!([]));
    };
    let s = q.snapshot;
    let lines: Value = s.lines.iter().map(|l| {
        let options: Vec<_> = l.options.iter().map(|o| &o.name).collect();
        json!({"item_id":l.item_id.to_string(),"name":l.name,"options":options,"option_ids":l.options.iter().map(|o|o.option_id.to_string()).collect::<Vec<_>>(),"quantity":l.quantity,
        "line_total_cents":l.total_cents,"line_total_text":money(l.total_cents,false)})
    }).collect();
    (
        json!({"revision":q.revision,"lines":lines,"subtotal_cents":s.subtotal,"subtotal_text":money(s.subtotal,false),
    "tax_cents":s.tax,"tax_text":money(s.tax,false),"total_cents":s.total,"total_text":money(s.total,false),
    "pickup_estimate_minutes":s.minutes}),
        s.problems,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contract_order() {
        let mut h = HeaderMap::new();
        h.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
        let line = json!({"item_id":"abcdefab-1234-1234-1234-123456789abc","quantity":1,"option_ids":[],"extra":1});
        for (lines, max, path, why) in [
            (json!([{"extra":1}]), 1, "lines[0].item_id", "missing"),
            (json!([line, null]), 2, "lines[0]", "unknown_field"),
            (json!([null]), 1, "lines[0]", "invalid"),
            (json!([null]), 0, "lines", "too_many"),
        ] {
            let body = json!({"based_on_revision":0,"lines":lines,"extra":1});
            let Err(f) = parse(&h, body.to_string().as_bytes(), true, max) else {
                panic!()
            };
            assert_eq!((f.field.as_str(), f.problem.as_str()), (path, why));
        }
        for (raw, expected) in [
            (
                json!({"other":1,"pickup_name":null}),
                ("details_version", "missing"),
            ),
            (
                json!({"details_version":0,"wants_texts":"yes","pickup_name":null}),
                ("pickup_name", "invalid"),
            ),
            (
                json!({"details_version":0,"other":true}),
                ("body", "unknown_field"),
            ),
        ] {
            let Err(field) = change(raw.as_object().unwrap()) else {
                panic!("invalid patch accepted")
            };
            assert_eq!((field.field.as_str(), field.problem.as_str()), expected);
        }
    }
    #[test]
    fn confirmation_body() {
        let mut h = HeaderMap::new();
        h.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
        for value in [
            "null",
            "true",
            "false",
            "-1",
            "1e1",
            "1.5",
            "2147483648",
            r#""1""#,
        ] {
            for key in ["revision", "details_version"] {
                let (r, v) = if key == "revision" {
                    (value, "0")
                } else {
                    ("1", value)
                };
                let text = format!(r#"{{"details_version":{v},"revision":{r}}}"#);
                let Err(f) = confirmation(&h, text.as_bytes()) else {
                    panic!()
                };
                assert_eq!((f.field.as_str(), f.problem.as_str()), (key, "invalid"))
            }
        }
        for (r, v) in [(1, 0), (i32::MAX, i32::MAX)] {
            let bytes = json!({"revision":r,"details_version":v}).to_string();
            assert!(
                matches!(confirmation(&h,bytes.as_bytes()),Ok(Request::Confirm(x,y)) if (x,y)==(r,v))
            );
        }
    }
    #[test]
    fn strict_identifier() {
        let canonical = "abcdefab-1234-1234-1234-123456789abc";
        assert!(identifier(&json!(canonical), "id").is_ok());
        for v in [
            json!(canonical.to_uppercase()),
            json!(canonical.replace('-', "")),
            json!(1),
            json!(null),
        ] {
            assert!(identifier(&v, "id").is_err());
        }
    }
}
