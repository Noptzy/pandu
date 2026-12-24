use pandu_domain::StorageError;
use pandu_domain::area::{
    AreaDensity, AreaRecord, AreaScore, Profile, ProfileWeights, ScoredArea, Verdict, rank_areas,
    rank_densities,
};

fn corrupt(error: impl std::fmt::Display) -> StorageError {
    StorageError::Corrupt(error.to_string())
}

pub fn score_areas(
    profile: Profile,
    records: Vec<AreaRecord>,
) -> Result<Vec<ScoredArea>, StorageError> {
    let weights = ProfileWeights::default_for(profile);
    let scores: Vec<AreaScore> = records
        .iter()
        .map(|record| AreaScore::compute(&record.facts.factors, &weights))
        .collect();
    let ranks = rank_areas(&scores).map_err(corrupt)?;
    let densities = records
        .iter()
        .map(|record| AreaDensity::new(record.counts, record.area_km2_scaled))
        .collect::<Result<Vec<_>, _>>()
        .map_err(corrupt)?;
    let density_ranks = rank_densities(&densities).map_err(corrupt)?;
    let mut board: Vec<ScoredArea> = records
        .into_iter()
        .enumerate()
        .map(|(index, record)| ScoredArea {
            id: record.id,
            name: record.name,
            population: record.population,
            area_km2_scaled: record.area_km2_scaled,
            counts: record.counts,
            facts: record.facts,
            score: scores[index].rounded(),
            rank: ranks[index],
            verdict: Verdict::from_score(scores[index]),
            density_per_km2: densities[index].per_km2(),
            density_rank: density_ranks[index],
        })
        .collect();
    board.sort_by_key(|area| area.rank);
    Ok(board)
}
