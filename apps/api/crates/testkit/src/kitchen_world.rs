use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Utc};
use pandu_application::auth::AuthenticatedOwner;
use pandu_domain::menu::{Category, MenuFields, MenuItem, Unit};
use pandu_domain::sales::{Sale, SaleFacts};
use uuid::Uuid;

use crate::fake_clock::FakeClock;
use crate::fake_import_store::FakeImportStore;
use crate::fake_kitchen_store::FakeKitchenStore;
use crate::fake_production_store::FakeProductionStore;
use crate::fake_sheet_reader::FakeSheetReader;

#[derive(Clone, Default)]
pub struct KitchenPorts {
    pub store: FakeKitchenStore,
    pub production: FakeProductionStore,
    pub previews: FakeImportStore,
    pub reader: FakeSheetReader,
    pub clock: FakeClock,
}

#[must_use]
pub fn kitchen_owner(number: u128) -> AuthenticatedOwner {
    AuthenticatedOwner {
        user_id: Uuid::from_u128(number),
        business_id: Uuid::from_u128(number + 1000),
    }
}

#[must_use]
pub fn sample_menu(business_id: Uuid, id: u128, name: &str) -> MenuItem {
    let created_at = Utc
        .with_ymd_and_hms(2026, 12, 1, 8, 0, 0)
        .single()
        .expect("a valid time");
    let fields = MenuFields {
        name: name.to_owned(),
        category: Category::Drink,
        price: 24_000,
        cost: 8_000,
        stock: 4,
        shelf_life_days: 3,
        unit: Unit::Glass,
    };
    MenuItem::create(Uuid::from_u128(id), business_id, fields, created_at)
}

#[must_use]
pub fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date written as YYYY-MM-DD")
}

#[must_use]
pub fn moment(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_000_000, 0).expect("a valid time") + TimeDelta::seconds(seconds)
}

#[must_use]
pub fn sample_sale(item: &MenuItem, id: u128, date: &str, quantity: u32) -> Sale {
    let date = day(date);
    let created_at = date.and_hms_opt(12, 0, 0).expect("noon exists").and_utc();
    Sale {
        id: Uuid::from_u128(id),
        business_id: item.business_id,
        facts: SaleFacts {
            menu_item_id: item.id,
            date,
            quantity,
            revenue: i64::from(quantity) * item.fields.price,
        },
        created_at,
    }
}
