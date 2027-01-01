//! Ordering sessions. Only a digest crosses the database boundary.
pub mod acceptance;
pub mod cart;
pub(crate) mod confirmation;
pub mod details;
mod tracking;
pub(crate) use tracking::Links;
pub(crate) mod recovery;
use crate::db::RestaurantTx;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as BASE64};
use chrono::{DateTime, TimeDelta, Utc};
use hmac::{Hmac, KeyInit, Mac};
use rand::{TryRng, rngs::SysRng};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Clone)]
pub struct Settings {
    pub idle: i64,
    pub max: i64,
    pub(crate) key: [u8; 32],
}

pub struct Session {
    pub id: Uuid,
    pub link: String,
    pub expires: DateTime<Utc>,
    pub issued: Option<String>,
}

pub(crate) fn credential(code: &str, value: &str) -> Option<[u8; 32]> {
    let (prefix, text) = value.split_once('.')?;
    if prefix != code || text.len() != 43 {
        return None;
    }
    let bytes: [u8; 32] = BASE64.decode(text).ok()?.try_into().ok()?;
    Some(Sha256::digest(bytes).into())
}

fn signature(key: &[u8; 32], id: Uuid) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("fixed length key");
    mac.update(id.to_string().as_bytes());
    BASE64.encode(mac.finalize().into_bytes())
}

impl Settings {
    fn expiry(&self, created: DateTime<Utc>, used: DateTime<Utc>) -> DateTime<Utc> {
        (created + TimeDelta::seconds(self.max)).min(used + TimeDelta::seconds(self.idle))
    }

    pub async fn session(
        &self,
        tx: &mut RestaurantTx,
        code: &str,
        digest: Option<[u8; 32]>,
        start: bool,
    ) -> Result<Option<Session>, sqlx::Error> {
        self.access(tx, code, digest, start, false).await
    }
    pub(crate) async fn access(
        &self,
        tx: &mut RestaurantTx,
        code: &str,
        digest: Option<[u8; 32]>,
        start: bool,
        editing: bool,
    ) -> Result<Option<Session>, sqlx::Error> {
        let restaurant = tx.restaurant_id();
        let location = tx.location_id().expect("location transaction");
        let answer = |id, created, used, issued| Session {
            id,
            link: format!("/o/{code}/order#{id}.{}", signature(&self.key, id)),
            expires: self.expiry(created, used),
            issued,
        };
        if let Some(hash) = digest
            && let Some(row) = sqlx::query!(
                "SELECT id,created_at,last_used_at FROM ordering_session
             WHERE restaurant_id=$1 AND location_id=$2 AND credential_hash=$3 FOR UPDATE",
                restaurant,
                location,
                &hash[..]
            )
            .fetch_optional(tx.connection())
            .await?
        {
            // A waiter must test expiry after obtaining the row, even across a deadline.
            let now = sqlx::query_scalar!(r#"SELECT clock_timestamp() AS "now!""#)
                .fetch_one(tx.connection())
                .await?;
            if now < self.expiry(row.created_at, row.last_used_at) {
                let used = now.max(row.last_used_at);
                sqlx::query!(
                    "UPDATE ordering_session SET last_used_at=$1
                    WHERE restaurant_id=$2 AND location_id=$3 AND id=$4
                    AND (NOT $5 OR NOT EXISTS(SELECT FROM quote WHERE restaurant_id=$2 AND location_id=$3 AND ordering_session_id=$4 AND status='accepted'))",
                    used,
                    restaurant,
                    location,
                    row.id, editing
                )
                .execute(tx.connection())
                .await?;
                return Ok(Some(answer(row.id, row.created_at, used, None)));
            }
        }
        if !start {
            return Ok(None);
        }
        let mut bytes = [0; 32];
        SysRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| sqlx::Error::Protocol("random source unavailable".into()))?;
        let hash = Sha256::digest(bytes);
        let row = sqlx::query!(
            "INSERT INTO ordering_session(restaurant_id,location_id,credential_hash)
            VALUES ($1,$2,$3) RETURNING id,created_at,last_used_at",
            restaurant,
            location,
            &hash[..]
        )
        .fetch_one(tx.connection())
        .await?;
        let issued = format!("{code}.{}", BASE64.encode(bytes));
        Ok(Some(answer(
            row.id,
            row.created_at,
            row.last_used_at,
            Some(issued),
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_vectors() {
        let text = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
        assert_eq!(BASE64.encode((0..32).collect::<Vec<u8>>()), text);
        let value = format!("all-hours.{text}");
        let hash = credential("all-hours", &value).unwrap();
        assert_eq!(
            hash.map(|b| format!("{b:02x}")).concat(),
            "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd"
        );
        assert!(credential("night-owl", &value).is_none());
        let cfg = Settings {
            idle: 7200,
            max: 86400,
            key: std::array::from_fn(|i| 255 - i as u8),
        };
        for (tail, want) in [
            ("11", "y4Zvci_8hXeEyfbqV7rCOCvVLKmlcTZGDayD9j-L9gY"),
            ("12", "jxhnG9wQZI1mRv9BAs7DJIR5J1YCJwID9h1Pm54J0C0"),
        ] {
            let id = format!("0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e{tail}")
                .parse()
                .unwrap();
            assert_eq!(signature(&cfg.key, id), want);
        }
        let created = "2026-12-28T18:00:00Z".parse().unwrap();
        for (used, want) in [
            ("2026-12-28T19:30:00Z", "2026-12-28T21:30:00Z"),
            ("2026-12-29T17:00:00Z", "2026-12-29T18:00:00Z"),
        ] {
            assert_eq!(
                cfg.expiry(created, used.parse().unwrap()),
                want.parse::<DateTime<Utc>>().unwrap()
            );
        }
    }
}
