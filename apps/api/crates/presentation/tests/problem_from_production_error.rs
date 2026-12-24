use axum::http::StatusCode;
use pandu_application::production::ProductionError;
use pandu_domain::StorageError;
use pandu_domain::production::{Criterion, WeightError};
use pandu_presentation::problem::ApiError;

fn outcome(error: ProductionError) -> (StatusCode, String, String) {
    let api = ApiError::from(error);
    let status = api.status_and_code().0;
    let (place, detail) = match api {
        ApiError::Invalid(issues) => (issues[0].location.clone(), issues[0].detail.clone()),
        _ => (String::new(), String::new()),
    };
    (status, place, detail)
}

#[test]
fn weight_problems_point_at_the_criterion_in_words_a_user_knows() {
    let out_of_range = outcome(ProductionError::InvalidWeights(WeightError::OutOfRange {
        criterion: Criterion::Margin,
        value: 101,
    }));
    let total = outcome(ProductionError::InvalidWeights(
        WeightError::TotalNotOneHundred { total: 99 },
    ));

    assert_eq!(out_of_range.1, "body.weights.margin");
    assert_eq!(total.1, "body.weights");
    assert!(total.2.contains("99"), "{}", total.2);
}

#[test]
fn every_other_outcome_has_its_status() {
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    for (error, status, place) in [
        (ProductionError::Selection, unprocessable, "body.preset"),
        (ProductionError::UnknownPreset, unprocessable, "body.preset"),
        (
            ProductionError::MissingWeight(Criterion::SpoilageRisk),
            unprocessable,
            "body.weights.basi",
        ),
        (
            ProductionError::NothingToProduce,
            unprocessable,
            "body.items",
        ),
        (
            ProductionError::Infrastructure(StorageError::Unavailable),
            StatusCode::SERVICE_UNAVAILABLE,
            "",
        ),
    ] {
        let found = outcome(error);

        assert_eq!((found.0, found.1.as_str()), (status, place));
    }
}
