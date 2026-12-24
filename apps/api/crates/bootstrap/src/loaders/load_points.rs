use std::collections::HashSet;

use sea_orm::sea_query::OnConflict;
use sea_orm::{ColumnTrait, DatabaseTransaction, QueryFilter, QuerySelect};

use super::point_table::PointTable;
use crate::error::BootstrapError;
use crate::seed_model::PointSeed;

const BATCH_SIZE: usize = 1_000;

type StoredPoint = (i64, String, String, f64, f64);
type Place<'a> = (&'a str, &'a str, u64, u64);

fn stored_place((_, label, name, lon, lat): &StoredPoint) -> Place<'_> {
    (label, name, lon.to_bits(), lat.to_bits())
}

fn seed_place(point: &PointSeed) -> Place<'_> {
    (
        &point.label,
        &point.name,
        point.lon.to_bits(),
        point.lat.to_bits(),
    )
}

pub async fn load_points<E: PointTable>(
    transaction: &DatabaseTransaction,
    points: &[PointSeed],
) -> Result<(), BootstrapError> {
    let stored = E::find()
        .select_only()
        .column(E::ID)
        .columns(E::PLACE)
        .into_tuple::<StoredPoint>()
        .all(transaction)
        .await?;
    let wanted: HashSet<Place<'_>> = points.iter().map(seed_place).collect();
    let existing: HashSet<Place<'_>> = stored.iter().map(stored_place).collect();
    let gone: Vec<i64> = stored
        .iter()
        .filter(|point| !wanted.contains(&stored_place(point)))
        .map(|point| point.0)
        .collect();
    let missing: Vec<&PointSeed> = points
        .iter()
        .filter(|point| !existing.contains(&seed_place(point)))
        .collect();
    delete::<E>(transaction, &gone).await?;
    insert::<E>(transaction, &missing).await?;
    tracing::info!(
        table = E::default().table_name(),
        points = points.len(),
        "points synced"
    );
    Ok(())
}

async fn delete<E: PointTable>(
    transaction: &DatabaseTransaction,
    ids: &[i64],
) -> Result<(), BootstrapError> {
    for batch in ids.chunks(BATCH_SIZE) {
        E::delete_many()
            .filter(E::ID.is_in(batch.iter().copied()))
            .exec(transaction)
            .await?;
    }
    Ok(())
}

async fn insert<E: PointTable>(
    transaction: &DatabaseTransaction,
    points: &[&PointSeed],
) -> Result<(), BootstrapError> {
    for batch in points.chunks(BATCH_SIZE) {
        E::insert_many(batch.iter().map(|point| E::row(point)))
            .on_conflict(OnConflict::columns(E::PLACE).do_nothing().to_owned())
            .exec_without_returning(transaction)
            .await?;
    }
    Ok(())
}
