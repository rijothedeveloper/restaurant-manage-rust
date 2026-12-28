//! Location-scoped reads. Keep archived rows for order validation.
mod hours;
pub use hours::*;

use crate::db::RestaurantTx;
use chrono::NaiveDate;
use std::collections::HashMap;
use uuid::Uuid;

pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub is_archived: bool,
    pub items: Vec<Item>,
}

pub struct Item {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub base_price_cents: i64,
    pub is_taxable: bool,
    pub is_staff_needed: bool,
    pub other_spoken_names: Vec<String>,
    pub dietary_labels: Vec<String>,
    pub sold_out_state: String,
    pub sold_out_business_date: Option<NaiveDate>,
    pub is_archived: bool,
    pub groups: Vec<Group>,
}

pub struct Group {
    pub id: Uuid,
    pub name: String,
    pub min_options: i32,
    pub max_options: i32,
    pub is_size: bool,
    pub options: Vec<Choice>,
}

#[derive(Clone)]
pub struct Choice {
    pub id: Uuid,
    pub name: String,
    pub price_added_cents: i64,
    pub size_price_cents: Option<i64>,
    pub is_archived: bool,
}

pub fn orderable(category: &Category, item: &Item) -> bool {
    !category.is_archived
        && !item.is_archived
        && item.groups.iter().all(|group| {
            group.options.iter().filter(|o| !o.is_archived).count() >= group.min_options as usize
        })
}

pub async fn whole_menu(tx: &mut RestaurantTx) -> Result<Vec<Category>, sqlx::Error> {
    let restaurant = tx.restaurant_id();
    let location = tx.location_id();
    // Assemble bottom up. Read each list in display order, even for groups
    // shared by items with different base prices.
    let mut choices: HashMap<Uuid, Vec<Choice>> = HashMap::new();
    for o in sqlx::query!(
        "SELECT modifier_group_id,id,name,price_added_cents,is_archived FROM modifier_option
         WHERE restaurant_id=$1 AND location_id=$2 ORDER BY display_order,id",
        restaurant,
        location
    )
    .fetch_all(tx.connection())
    .await?
    {
        choices
            .entry(o.modifier_group_id)
            .or_default()
            .push(Choice {
                id: o.id,
                name: o.name,
                price_added_cents: o.price_added_cents,
                size_price_cents: None,
                is_archived: o.is_archived,
            });
    }
    let mut groups: HashMap<Uuid, Vec<Group>> = HashMap::new();
    for g in sqlx::query!(
        "SELECT link.menu_item_id,g.id,g.name,g.min_options,g.max_options,g.is_size
         FROM item_modifier_group link JOIN modifier_group g
           ON (g.restaurant_id,g.location_id,g.id)=(link.restaurant_id,link.location_id,link.modifier_group_id)
         WHERE link.restaurant_id=$1 AND link.location_id=$2 ORDER BY link.display_order,g.id",
        restaurant, location
    )
    .fetch_all(tx.connection())
    .await?
    {
        groups.entry(g.menu_item_id).or_default().push(Group {
            id: g.id,
            name: g.name,
            min_options: g.min_options,
            max_options: g.max_options,
            is_size: g.is_size,
            options: choices.get(&g.id).cloned().unwrap_or_default(),
        });
    }
    let mut items: HashMap<Uuid, Vec<Item>> = HashMap::new();
    for i in sqlx::query!(
        "SELECT menu_category_id,id,name,description,base_price_cents,is_taxable,is_staff_needed,
                other_spoken_names,dietary_labels,sold_out_state,sold_out_business_date,is_archived
         FROM menu_item WHERE restaurant_id=$1 AND location_id=$2 ORDER BY display_order,id",
        restaurant,
        location
    )
    .fetch_all(tx.connection())
    .await?
    {
        let mut item_groups = groups.remove(&i.id).unwrap_or_default();
        for g in item_groups.iter_mut().filter(|g| g.is_size) {
            for o in &mut g.options {
                o.size_price_cents = Some(
                    i.base_price_cents
                        .checked_add(o.price_added_cents)
                        .ok_or_else(|| sqlx::Error::Protocol("size price overflow".into()))?,
                );
            }
        }
        items.entry(i.menu_category_id).or_default().push(Item {
            id: i.id,
            name: i.name,
            description: i.description,
            base_price_cents: i.base_price_cents,
            is_taxable: i.is_taxable,
            is_staff_needed: i.is_staff_needed,
            other_spoken_names: i.other_spoken_names,
            dietary_labels: i.dietary_labels,
            sold_out_state: i.sold_out_state,
            sold_out_business_date: i.sold_out_business_date,
            is_archived: i.is_archived,
            groups: item_groups,
        });
    }
    Ok(sqlx::query!(
        "SELECT id,name,is_archived FROM menu_category
         WHERE restaurant_id=$1 AND location_id=$2 ORDER BY display_order,id",
        restaurant,
        location
    )
    .fetch_all(tx.connection())
    .await?
    .into_iter()
    .map(|c| Category {
        id: c.id,
        name: c.name,
        is_archived: c.is_archived,
        items: items.remove(&c.id).unwrap_or_default(),
    })
    .collect())
}
