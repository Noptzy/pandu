mod load_areas;
mod load_points;
pub mod point_table;
pub mod upsert_changed;

use pandu_infrastructure::db::entities::{crowd_puller, fnb_point};
use sea_orm::{DatabaseConnection, TransactionTrait};

use crate::error::BootstrapError;
use crate::seed_model::SeedData;

pub use load_areas::load_areas;
pub use load_points::load_points;
pub use point_table::PointTable;

pub async fn run_all(db: &DatabaseConnection, seed: &SeedData) -> Result<(), BootstrapError> {
    let transaction = db.begin().await?;
    load_areas(&transaction, &seed.areas).await?;
    load_points::<fnb_point::Entity>(&transaction, &seed.fnb_points).await?;
    load_points::<crowd_puller::Entity>(&transaction, &seed.crowd_pullers).await?;
    transaction.commit().await?;
    Ok(())
}
