use super::CopyDb;
use uuid::{Uuid, uuid};

pub const A: Uuid = uuid!("01900000-0000-7000-8000-000000000001");
pub const B: Uuid = uuid!("01900000-0000-7000-8000-000000000002");
pub const MAIN: Uuid = uuid!("01900000-0000-7000-8001-000000000001");
pub const ANNEX: Uuid = uuid!("01900000-0000-7000-8001-000000000002");
pub const OWL: Uuid = uuid!("01900000-0000-7000-8001-000000000003");

pub async fn seeded() -> CopyDb {
    let db = CopyDb::new();
    db.fixture(include_str!("../../../dev/restaurants.sql"))
        .await;
    db.fixture(include_str!("../../../dev/locations.sql")).await;
    db
}
