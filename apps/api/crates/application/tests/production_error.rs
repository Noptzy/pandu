use pandu_application::production::ProductionError;
use pandu_domain::production::Criterion;

#[test]
fn a_missing_weight_names_its_criterion() {
    assert_eq!(
        ProductionError::MissingWeight(Criterion::Growth).to_string(),
        "bobot tumbuh belum diisi"
    );
}
