//! A partial update never clears a previously supplied detail.
use crate::db::RestaurantTx;
use uuid::Uuid;

#[derive(Default)]
pub struct Change {
    pub version: i32,
    pub name: Option<String>,
    pub number: Option<String>,
    pub allergy: Option<String>,
    pub texts: Option<bool>,
}

#[derive(PartialEq, Eq)]
pub struct Details {
    pub details_version: i32,
    pub pickup_name: Option<String>,
    pub(super) contact_number: Option<String>,
    pub allergy_answer: String,
    pub wants_texts: Option<bool>,
}

pub fn name(raw: &str) -> Result<String, &'static str> {
    let value = raw.trim();
    if value.chars().count() > 60 {
        return Err("too_long");
    }
    if value.is_empty() || value.chars().any(char::is_control) {
        return Err("invalid");
    }
    Ok(value.to_owned())
}

pub fn number(raw: &str) -> Option<String> {
    let clean: String = raw
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.' | '(' | ')'))
        .collect();
    let local = clean
        .strip_prefix("+1")
        .or_else(|| clean.strip_prefix('1'))
        .unwrap_or(&clean);
    let bytes = local.as_bytes();
    (bytes.len() == 10
        && bytes.iter().all(u8::is_ascii_digit)
        && bytes[0] >= b'2'
        && bytes[3] >= b'2')
        .then(|| format!("+1{local}"))
}

impl Details {
    pub fn last_four(&self) -> Option<&str> {
        self.contact_number.as_ref().map(|s| &s[8..])
    }

    fn apply(&mut self, change: Change) -> Result<&'static str, sqlx::Error> {
        let mut next = Self {
            details_version: self.details_version,
            pickup_name: change.name.or_else(|| self.pickup_name.clone()),
            contact_number: change.number.or_else(|| self.contact_number.clone()),
            allergy_answer: change
                .allergy
                .unwrap_or_else(|| self.allergy_answer.clone()),
            wants_texts: change.texts.or(self.wants_texts),
        };
        if next == *self {
            return Ok("saved");
        }
        if change.version != self.details_version {
            return Ok("stale");
        }
        next.details_version = self
            .details_version
            .checked_add(1)
            .ok_or_else(|| sqlx::Error::Protocol("details version exhausted".into()))?;
        *self = next;
        Ok("saved")
    }
}

pub async fn read(tx: &mut RestaurantTx, id: Uuid) -> Result<Details, sqlx::Error> {
    sqlx::query_as!(
        Details,
        "SELECT details_version,pickup_name,contact_number,allergy_answer,wants_texts
    FROM ordering_session WHERE restaurant_id=$1 AND location_id=$2 AND id=$3 FOR UPDATE",
        tx.restaurant_id(),
        tx.location_id(),
        id
    )
    .fetch_one(tx.connection())
    .await
}

pub async fn save(
    tx: &mut RestaurantTx,
    id: Uuid,
    change: Change,
) -> Result<(&'static str, Details), sqlx::Error> {
    let mut details = read(tx, id).await?;
    let version = details.details_version;
    let outcome = details.apply(change)?;
    if version != details.details_version {
        sqlx::query!(
        "UPDATE ordering_session SET pickup_name=$4,contact_number=$5,
        allergy_answer=$6, allergy_answered_at=CASE WHEN allergy_answer<>$6 THEN statement_timestamp() ELSE allergy_answered_at END,
        wants_texts=$7, wants_texts_at=CASE WHEN wants_texts IS DISTINCT FROM $7 THEN statement_timestamp() ELSE wants_texts_at END,
        details_version=$8 WHERE restaurant_id=$1 AND location_id=$2 AND id=$3",
        tx.restaurant_id(), tx.location_id(), id,
        details.pickup_name, details.contact_number, details.allergy_answer,
        details.wants_texts, details.details_version
        )
        .execute(tx.connection()).await?;
    }
    Ok((outcome, details))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalized_patch() {
        assert_eq!(name("\u{2003}Test ").unwrap(), "Test");
        assert_eq!(name(&"🍉".repeat(61)), Err("too_long"));
        assert_eq!(number("1(415)555-2671").as_deref(), Some("+14155552671"));
        assert!(number("415\u{2003}5552671").is_none());
        let mut d = Details {
            details_version: 1,
            pickup_name: None,
            contact_number: None,
            allergy_answer: "no".into(),
            wants_texts: Some(false),
        };
        assert_eq!(
            d.apply(Change {
                allergy: Some("no".into()),
                ..Default::default()
            })
            .unwrap(),
            "saved"
        );
        assert_eq!(
            d.apply(Change {
                texts: Some(true),
                ..Default::default()
            })
            .unwrap(),
            "stale"
        );
        assert_eq!(d.details_version, 1);
        assert_eq!(
            d.apply(Change {
                version: 1,
                name: Some("Test".into()),
                ..Default::default()
            })
            .unwrap(),
            "saved"
        );
        assert_eq!((d.details_version, d.wants_texts), (2, Some(false)));
    }
}
