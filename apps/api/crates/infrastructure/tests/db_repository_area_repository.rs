#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_application::area::{CompareAreasUseCase, ListAreasUseCase};
use pandu_domain::StorageError;
use pandu_domain::area::{AreaRepository, FactorKey, FactorReading, Profile};
use pandu_infrastructure::db::repository::SeaOrmAreaRepository;
use pandu_testkit::{FakeScoreCache, TestPostgres};
use sea_orm::ConnectionTrait;
use seeded::seeded_postgres;

async fn repository() -> (TestPostgres, SeaOrmAreaRepository) {
    let postgres = seeded_postgres().await;
    let repository = SeaOrmAreaRepository::new(postgres.connection.clone());
    (postgres, repository)
}

#[tokio::test]
async fn reads_thirty_areas_in_id_order() {
    let (_postgres, repository) = repository().await;
    let records = repository.list(Profile::Coffee).await.expect("lists");
    let ids: Vec<i16> = records.iter().map(|record| record.id).collect();
    assert_eq!(ids, (0..30).collect::<Vec<i16>>());
    let mut names: Vec<&str> = records.iter().map(|record| record.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 30);
}

#[tokio::test]
async fn maps_the_first_area_exactly_as_seeded() {
    let (_postgres, repository) = repository().await;
    let records = repository.list(Profile::Coffee).await.expect("lists");
    let sukasari = &records[0];
    assert_eq!(sukasari.name, "Sukasari");
    assert_eq!(sukasari.population, 79_226);
    assert_eq!(sukasari.area_km2_scaled, 6_260_000);
    assert_eq!(sukasari.counts.cafe, 57);
    assert_eq!(sukasari.counts.restaurant, 137);
    assert_eq!(sukasari.counts.snack, 12);
    assert_eq!(sukasari.facts.confidence, "Tinggi");
    assert_eq!(sukasari.facts.competitors, 80);
    assert_eq!(sukasari.facts.competitors_certain, 58);
    assert_eq!(sukasari.facts.potential_customers, 64_860);
    assert_eq!(sukasari.facts.reasons.len(), 2);
    assert_eq!(sukasari.facts.factors.get(FactorKey::Demand), 379_310);
    let shown: Vec<u8> = FactorKey::ALL
        .map(|key| FactorReading::of(&sukasari.facts.factors, key).value)
        .to_vec();
    assert_eq!(shown, [38, 21, 82, 34, 47, 66]);
}

#[tokio::test]
async fn both_profiles_list_thirty_areas() {
    let (_postgres, repository) = repository().await;
    for profile in Profile::ALL {
        let records = repository.list(profile).await.expect("lists");
        assert_eq!(records.len(), 30, "{}", profile.as_str());
    }
}

#[tokio::test]
async fn an_empty_area_table_gives_an_empty_list() {
    let (postgres, repository) = repository().await;
    postgres
        .connection
        .execute_unprepared("DELETE FROM area")
        .await
        .expect("areas are deleted");
    assert_eq!(repository.list(Profile::Coffee).await, Ok(Vec::new()));
}

#[tokio::test]
async fn an_area_without_factors_for_the_profile_is_corrupt() {
    let (postgres, repository) = repository().await;
    postgres
        .connection
        .execute_unprepared("DELETE FROM area_factor WHERE area_id = 3 AND profile = 'coffee'")
        .await
        .expect("factor is deleted");
    let error = repository
        .list(Profile::Coffee)
        .await
        .expect_err("one is missing");
    assert!(matches!(error, StorageError::Corrupt(_)));
    assert_eq!(
        repository
            .list(Profile::Eatery)
            .await
            .expect("eatery is whole")
            .len(),
        30
    );
}

#[tokio::test]
async fn a_closed_connection_is_unavailable_not_a_panic() {
    let (postgres, repository) = repository().await;
    postgres
        .connection
        .clone()
        .close()
        .await
        .expect("connection closes");
    assert_eq!(
        repository.list(Profile::Coffee).await,
        Err(StorageError::Unavailable)
    );
}

#[tokio::test]
async fn the_use_cases_rank_the_real_data_like_the_prototype() {
    let (_postgres, repository) = repository().await;
    let cache = FakeScoreCache::default();
    let list = ListAreasUseCase::new(repository.clone(), cache.clone());
    let compare = CompareAreasUseCase::new(repository, cache);
    let coffee = list.execute("coffee").await.expect("lists");
    assert_eq!(coffee[0].name, "Kiaracondong");
    assert_eq!(coffee[0].rank.get(), 1);
    let densest = coffee
        .iter()
        .find(|area| area.density_rank.get() == 1)
        .expect("one area is densest");
    assert_eq!(densest.name, "Bandung Wetan");
    assert_eq!(densest.density_per_km2, 212);
    let result = compare
        .execute(&[1, 12, 6], "coffee")
        .await
        .expect("compares");
    assert_eq!(
        result.comparison.summary,
        "Coblong unggul dengan skor 54. Paling kuat di penarik keramaian (100), paling lemah di persaingan (10)."
    );
}
