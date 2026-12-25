use super::CopyDb;
use uuid::{Uuid, uuid};

pub const CAFE: Uuid = uuid!("01900000-0000-7000-8001-000000000004");
pub const BIRYANI: Uuid = uuid!("01900000-0000-7000-8003-000000000201");

pub async fn with_menu() -> CopyDb {
    let copy = CopyDb::new();
    for sql in [
        include_str!("../../../dev/restaurants.sql"),
        include_str!("../../../dev/locations.sql"),
        include_str!("../../../dev/menu.sql"),
        include_str!("../../../dev/hours.sql"),
    ] {
        copy.fixture(sql).await;
    }
    copy
}
