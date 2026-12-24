use pandu_infrastructure::db::entities::{area, area_factor};
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter};

use super::upsert_changed::update_when_changed;
use crate::error::BootstrapError;
use crate::seed_model::{AreaSeed, ProfileSeed};

pub async fn load_areas(
    transaction: &DatabaseTransaction,
    areas: &[AreaSeed],
) -> Result<(), BootstrapError> {
    area::Entity::delete_many()
        .filter(area::Column::Id.is_not_in(areas.iter().map(|seed| seed.id)))
        .exec(transaction)
        .await?;
    if !areas.is_empty() {
        upsert_areas(transaction, areas).await?;
        upsert_factors(transaction, areas).await?;
    }
    tracing::info!(areas = areas.len(), "areas synced");
    Ok(())
}

async fn upsert_areas(
    transaction: &DatabaseTransaction,
    areas: &[AreaSeed],
) -> Result<(), BootstrapError> {
    use area::Column;
    let changed = update_when_changed(
        [Column::Id],
        &[
            Column::Name,
            Column::Population,
            Column::AreaM2,
            Column::CountCafe,
            Column::CountRestaurant,
            Column::CountSnack,
            Column::Geometry,
        ],
        Column::UpdatedAt,
    );
    area::Entity::insert_many(areas.iter().map(area_row))
        .on_conflict(changed)
        .exec_without_returning(transaction)
        .await?;
    Ok(())
}

async fn upsert_factors(
    transaction: &DatabaseTransaction,
    areas: &[AreaSeed],
) -> Result<(), BootstrapError> {
    use area_factor::Column;
    let changed = update_when_changed(
        [Column::AreaId, Column::Profile],
        &[
            Column::FactorD,
            Column::FactorF,
            Column::FactorP,
            Column::FactorK,
            Column::FactorA,
            Column::FactorG,
            Column::Confidence,
            Column::Competitors,
            Column::CompetitorsCertain,
            Column::PotentialCustomers,
            Column::Reasons,
            Column::Risks,
        ],
        Column::UpdatedAt,
    );
    let rows = areas.iter().flat_map(|seed| {
        seed.profiles
            .iter()
            .map(|profile| factor_row(seed.id, profile))
    });
    area_factor::Entity::insert_many(rows)
        .on_conflict(changed)
        .exec_without_returning(transaction)
        .await?;
    Ok(())
}

fn area_row(seed: &AreaSeed) -> area::ActiveModel {
    area::ActiveModel {
        id: Set(seed.id),
        name: Set(seed.name.clone()),
        population: Set(seed.population),
        area_m2: Set(seed.area_m2),
        count_cafe: Set(seed.count_cafe),
        count_restaurant: Set(seed.count_restaurant),
        count_snack: Set(seed.count_snack),
        geometry: Set(seed.geometry.clone()),
        ..Default::default()
    }
}

fn factor_row(area_id: i16, seed: &ProfileSeed) -> area_factor::ActiveModel {
    area_factor::ActiveModel {
        area_id: Set(area_id),
        profile: Set(seed.profile.to_owned()),
        factor_d: Set(seed.factors.d),
        factor_f: Set(seed.factors.f),
        factor_p: Set(seed.factors.p),
        factor_k: Set(seed.factors.k),
        factor_a: Set(seed.factors.a),
        factor_g: Set(seed.factors.g),
        confidence: Set(seed.confidence.clone()),
        competitors: Set(seed.competitors),
        competitors_certain: Set(seed.competitors_certain),
        potential_customers: Set(seed.potential_customers),
        reasons: Set(seed.reasons.clone()),
        risks: Set(seed.risks.clone()),
        ..Default::default()
    }
}
