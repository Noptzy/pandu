use std::time::Duration;

use chrono::TimeDelta;
use pandu_domain::ports::{Clock, PendingImport};
use pandu_domain::sales::SaleFacts;
use pandu_domain::user::Account;
use uuid::Uuid;

use crate::fake_clock::FakeClock;
use crate::fake_import_store::StoredPreview;
use crate::fake_sheet_reader::text_table;
use crate::kitchen_world::{KitchenPorts, day, sample_menu, sample_sale};

pub const SEEDED_MENU_ITEM_ID: Uuid = Uuid::from_u128(0x5b2e_91c4_6a0d_4f17_b3d8_2a9c_7e15_c0f1);
pub const SEEDED_SALE_ID: Uuid = Uuid::from_u128(0x9d47_3a18_2c5b_4e62_8f90_6b1d_4c28_5a1e);
pub const SEEDED_IMPORT_TOKEN: &str = "token-pratinjau-contoh";

#[must_use]
pub fn seeded_kitchen(owner: &Account, clock: FakeClock) -> KitchenPorts {
    let ports = KitchenPorts {
        clock,
        ..KitchenPorts::default()
    };
    let business_id = owner.business.id();
    let item = sample_menu(business_id, SEEDED_MENU_ITEM_ID.as_u128(), "Cappuccino");
    ports.store.seed_menu(item.clone());
    ports.store.seed_sale(sample_sale(
        &item,
        SEEDED_SALE_ID.as_u128(),
        "2026-12-16",
        12,
    ));
    ports.previews.seed(
        business_id,
        StoredPreview {
            token: SEEDED_IMPORT_TOKEN.to_owned(),
            pending: PendingImport {
                rows: vec![SaleFacts {
                    menu_item_id: item.id,
                    date: day("2026-12-17"),
                    quantity: 3,
                    revenue: 72_000,
                }],
                expires_at: ports.clock.now() + TimeDelta::minutes(15),
            },
            time_to_live: Duration::from_mins(15),
        },
    );
    ports.reader.answer_with(text_table(&[
        &["tanggal", "produk", "jumlah", "pendapatan"],
        &["2026-12-17", "Cappuccino", "3", "72000"],
    ]));
    ports
}
