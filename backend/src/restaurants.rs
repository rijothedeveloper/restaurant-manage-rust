use crate::db::RestaurantTx;
use uuid::Uuid;

pub struct Restaurant {
    pub id: Uuid,
    pub name: String,
    pub status: String,
}

pub struct Location {
    pub id: Uuid,
    pub restaurant_id: Uuid,
    pub name: String,
    pub public_code: String,
    pub address: String,
    pub time_zone: String,
    pub contact_number: String,
    pub preparation_minutes: i32,
    pub status: String,
}

pub async fn restaurant(tx: &mut RestaurantTx) -> Result<Option<Restaurant>, sqlx::Error> {
    sqlx::query_as!(
        Restaurant,
        "SELECT id,name,status FROM restaurant WHERE id=$1",
        tx.restaurant_id()
    )
    .fetch_optional(tx.connection())
    .await
}

pub async fn locations(tx: &mut RestaurantTx) -> Result<Vec<Location>, sqlx::Error> {
    sqlx::query_as!(
        Location,
        "SELECT id,restaurant_id,name,public_code,status,address,time_zone,contact_number,preparation_minutes FROM location
         WHERE restaurant_id=$1 AND ($2::uuid IS NULL OR id=$2) ORDER BY id",
        tx.restaurant_id(),
        tx.location_id()
    )
    .fetch_all(tx.connection())
    .await
}
