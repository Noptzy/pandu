use chrono::{TimeZone, Utc};
use pandu_domain::business::{Business, BusinessName};
use pandu_domain::user::{Account, Email, PersonName, User};
use uuid::Uuid;

use crate::fake_password_hasher::FakePasswordHasher;

pub const SAMPLE_PASSWORD: &str = "kata-sandi-panjang";

#[must_use]
pub fn sample_account(email: &str, business_name: &str) -> Account {
    let registered_at = Utc
        .with_ymd_and_hms(2026, 12, 1, 8, 0, 0)
        .single()
        .expect("a valid time");
    let user = User::register(
        Uuid::new_v4(),
        PersonName::parse("Rani Lestari").expect("a valid name"),
        Email::parse(email).expect("a valid email"),
        FakePasswordHasher::hash_of(SAMPLE_PASSWORD),
        registered_at,
    );
    let business = Business::create(
        Uuid::new_v4(),
        user.id(),
        BusinessName::parse(business_name).expect("a valid business name"),
        registered_at,
    );
    Account { user, business }
}
