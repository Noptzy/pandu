#![forbid(unsafe_code)]

use sea_orm_migration::{MigrationTrait, MigratorTrait};

mod lock_timeout;
mod m0001_areas;
mod m0002_accounts;
mod m0003_approvals;
mod m0004_watchlist;
mod m0005_menu;
mod m0006_sales;
mod m0007_production;
mod m0008_assistant;
mod m0009_reset_pending;
mod m20261224_000001_sessions;
mod m20261224_000002_email_outbox;
mod m20261224_000003_idempotency;
mod m20261224_000004_business_isolation;
mod m20261224_000005_assistant_evidence;

pub struct Migrator;

impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m0001_areas::Migration),
            Box::new(m0002_accounts::Migration),
            Box::new(m0003_approvals::Migration),
            Box::new(m0004_watchlist::Migration),
            Box::new(m0005_menu::Migration),
            Box::new(m0006_sales::Migration),
            Box::new(m0007_production::Migration),
            Box::new(m0008_assistant::Migration),
            Box::new(m0009_reset_pending::Migration),
            Box::new(m20261224_000001_sessions::Migration),
            Box::new(m20261224_000002_email_outbox::Migration),
            Box::new(m20261224_000003_idempotency::Migration),
            Box::new(m20261224_000004_business_isolation::Migration),
            Box::new(m20261224_000005_assistant_evidence::Migration),
        ]
    }
}
