use std::fs;
use std::path::Path;

use pandu_domain::area::density::AREA_SCALE;
use pandu_domain::area::ranking::RankError;
use pandu_domain::area::{AreaDensity, DensityError, FnbCounts, Rank, rank_densities};
use serde_json::Value;

const PROTOTYPE_NAMES: &str = "Bandung Wetan,Sumur Bandung,Coblong,Lengkong,Sukajadi,\
Astanaanyar,Cicendo,Regol,Andir,Batununggal,Sukasari,Cibeunying Kaler,Bojongloa Kaler,\
Antapani,Bojongloa Kidul,Cibeunying Kidul,Cidadap,Buahbatu,Kiaracondong,Gedebage,\
Babakan Ciparay,Bandung Kidul,Rancasari,Cinambo,Ujungberung,Arcamanik,Panyileukan,\
Bandung Kulon,Cibiru,Mandalajati";

const PROTOTYPE_DENSITIES: [u64; 30] = [
    212, 145, 105, 81, 62, 54, 47, 44, 41, 40, 33, 32, 28, 28, 25, 24, 22, 16, 15, 14, 13, 13, 12,
    12, 11, 11, 9, 9, 7, 7,
];

struct SeedArea {
    name: String,
    density: AreaDensity,
}

fn scaled_km2(value: &Value) -> u64 {
    let text = value.to_string();
    let (whole, fraction) = text.split_once('.').unwrap_or((text.as_str(), ""));
    let whole: u64 = whole.parse().expect("whole km2");
    let fraction: u64 = format!("{fraction:0<6}").parse().expect("fraction km2");
    whole * AREA_SCALE + fraction
}

fn count(value: &Value) -> u32 {
    u32::try_from(value.as_u64().expect("count")).expect("count fits")
}

fn seed_areas() -> Vec<SeedArea> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bootstrap/seed/area-facts.json");
    let rows: Value =
        serde_json::from_str(&fs::read_to_string(path).expect("seed is readable")).expect("json");
    rows.as_array()
        .expect("area rows")
        .iter()
        .map(|row| {
            let counts = FnbCounts {
                cafe: count(&row["counts"]["cafe"]),
                restaurant: count(&row["counts"]["restaurant"]),
                snack: count(&row["counts"]["snack"]),
            };
            SeedArea {
                name: row["name"].as_str().expect("name").to_owned(),
                density: AreaDensity::new(counts, scaled_km2(&row["area_km2"])).expect("area"),
            }
        })
        .collect()
}

fn density(points: u32, hundredths_of_km2: u64) -> AreaDensity {
    let counts = FnbCounts {
        cafe: points,
        restaurant: 0,
        snack: 0,
    };
    AreaDensity::new(counts, hundredths_of_km2 * AREA_SCALE / 100).expect("positive area")
}

fn ranks_of(areas: &[AreaDensity]) -> Vec<u8> {
    rank_densities(areas)
        .expect("within the limit")
        .into_iter()
        .map(Rank::get)
        .collect()
}

#[test]
fn bandung_wetan_is_the_densest_district() {
    let seed = seed_areas();
    let densities: Vec<AreaDensity> = seed.iter().map(|area| area.density).collect();
    let ranks = rank_densities(&densities).expect("thirty areas");
    let wetan = seed
        .iter()
        .position(|area| area.name == "Bandung Wetan")
        .expect("in seed");
    assert_eq!(ranks[wetan].get(), 1);
    assert_eq!(ranks[wetan].class(), 4);
    assert_eq!(seed[wetan].density.points(), 720);
    assert_eq!(seed[wetan].density.per_km2(), 212);
}

#[test]
fn ranking_of_all_thirty_equals_the_prototype_density_ranking() {
    let seed = seed_areas();
    let densities: Vec<AreaDensity> = seed.iter().map(|area| area.density).collect();
    let ranks = rank_densities(&densities).expect("thirty areas");
    let mut ordered: Vec<(u8, &str, u64)> = seed
        .iter()
        .zip(&ranks)
        .map(|(area, rank)| (rank.get(), area.name.as_str(), area.density.per_km2()))
        .collect();
    ordered.sort_unstable();
    let names: Vec<&str> = ordered.iter().map(|row| row.1).collect();
    let densities: Vec<u64> = ordered.iter().map(|row| row.2).collect();
    assert_eq!(names, PROTOTYPE_NAMES.split(',').collect::<Vec<&str>>());
    assert_eq!(densities, PROTOTYPE_DENSITIES);
    let positions: Vec<u8> = ordered.iter().map(|row| row.0).collect();
    assert_eq!(positions, (1..=30).collect::<Vec<u8>>());
}

#[test]
fn classes_follow_six_areas_per_step() {
    let areas: Vec<AreaDensity> = (0..30).rev().map(|value| density(value + 1, 100)).collect();
    let classes: Vec<u8> = rank_densities(&areas)
        .expect("thirty areas")
        .into_iter()
        .map(Rank::class)
        .collect();
    let expected: Vec<u8> = (0..30).map(|index| 4 - index / 6).collect();
    assert_eq!(classes, expected);
}

#[test]
fn zero_points_is_a_valid_density_ranked_last() {
    let areas = [density(0, 100), density(5, 100), density(1, 100)];
    assert_eq!(areas[0].per_km2(), 0);
    assert_eq!(ranks_of(&areas), [3, 1, 2]);
}

#[test]
fn zero_area_is_rejected() {
    let counts = FnbCounts {
        cafe: 10,
        restaurant: 0,
        snack: 0,
    };
    assert_eq!(AreaDensity::new(counts, 0), Err(DensityError::ZeroArea));
    assert_eq!(
        DensityError::ZeroArea.to_string(),
        "luas wilayah harus lebih dari 0 km²"
    );
}

#[test]
fn equal_densities_rank_by_input_order() {
    let areas = [density(100, 200), density(50, 100), density(150, 300)];
    assert_eq!(ranks_of(&areas), [1, 2, 3]);
    let reversed = [density(150, 300), density(50, 100), density(100, 200)];
    assert_eq!(ranks_of(&reversed), [1, 2, 3]);
}

#[test]
fn per_km2_rounds_half_up_like_the_prototype() {
    assert_eq!(density(25, 200).per_km2(), 13);
    assert_eq!(density(2_499, 20_000).per_km2(), 12);
    assert_eq!(density(2_500, 20_000).per_km2(), 13);
    assert_eq!(density(1, 300).per_km2(), 0);
    assert_eq!(density(3, 200).per_km2(), 2);
}

#[test]
fn counts_add_cafes_restaurants_and_snacks() {
    let counts = FnbCounts {
        cafe: 57,
        restaurant: 137,
        snack: 12,
    };
    assert_eq!(counts.total(), 206);
    let huge = FnbCounts {
        cafe: u32::MAX,
        restaurant: u32::MAX,
        snack: u32::MAX,
    };
    assert_eq!(huge.total(), 3 * u64::from(u32::MAX));
}

#[test]
fn extreme_values_do_not_overflow() {
    let huge = FnbCounts {
        cafe: u32::MAX,
        restaurant: u32::MAX,
        snack: u32::MAX,
    };
    let tiny = AreaDensity::new(huge, 1).expect("positive area");
    let vast = AreaDensity::new(huge, u64::MAX).expect("positive area");
    assert_eq!(tiny.per_km2(), 3 * u64::from(u32::MAX) * AREA_SCALE);
    assert_eq!(vast.per_km2(), 0);
    assert_eq!(ranks_of(&[vast, tiny]), [2, 1]);
}

#[test]
fn the_ranking_rejects_more_than_thirty_areas() {
    let thirty: Vec<AreaDensity> = (0..30).map(|value| density(value, 100)).collect();
    assert_eq!(ranks_of(&thirty).len(), 30);
    let thirty_one: Vec<AreaDensity> = (0..31).map(|value| density(value, 100)).collect();
    assert_eq!(
        rank_densities(&thirty_one),
        Err(RankError::TooManyAreas(31))
    );
    assert_eq!(rank_densities(&[]), Ok(Vec::new()));
}
