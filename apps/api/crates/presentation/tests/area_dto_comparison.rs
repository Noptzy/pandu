use pandu_application::area::{AreaComparison, AreaError, CompareAreasUseCase};
use pandu_domain::area::Profile;
use pandu_presentation::area::dto::ComparisonResponse;
use pandu_presentation::problem::ApiError;
use pandu_testkit::{FakeAreaRepository, FakeScoreCache, thirty_area_records};

async fn comparison(ids: &[i16]) -> Result<AreaComparison, AreaError> {
    let repository =
        FakeAreaRepository::default().with_records(Profile::Coffee, thirty_area_records());
    CompareAreasUseCase::new(repository, FakeScoreCache::default())
        .execute(ids, "coffee")
        .await
}

#[tokio::test]
async fn the_winner_is_looked_up_by_its_position_in_the_compared_areas() {
    let result = comparison(&[1, 30, 10]).await.unwrap();

    let response = ComparisonResponse::try_from(&result).unwrap();

    assert_eq!(response.winner.id, 30);
    assert_eq!(response.winner.name, "Area 30");
    assert_eq!(response.areas.len(), 3);
    assert_eq!(response.summary, result.comparison.summary);
}

#[tokio::test]
async fn a_winner_outside_the_list_is_an_internal_error_not_a_panic() {
    let mut result = comparison(&[1, 30]).await.unwrap();
    result.comparison.winner_index = 7;

    assert_eq!(
        ComparisonResponse::try_from(&result),
        Err(ApiError::Internal)
    );
}

#[tokio::test]
async fn the_strongest_and_weakest_readings_are_copied() {
    let result = comparison(&[30, 1]).await.unwrap();

    let response = ComparisonResponse::try_from(&result).unwrap();

    assert_eq!(response.strongest.value, 90);
    assert_eq!(response.weakest.value, 50);
}
