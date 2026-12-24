use pandu_domain::production::{CRITERIA_COUNT, Criterion, CriterionKind};

#[test]
fn codes_are_the_six_prototype_keys_in_order() {
    let codes: Vec<&str> = Criterion::ALL.iter().map(|item| item.code()).collect();
    assert_eq!(
        codes,
        ["jual", "margin", "tumbuh", "putar", "biaya", "basi"]
    );
}

#[test]
fn labels_are_the_prototype_copy_in_order() {
    let labels: Vec<&str> = Criterion::ALL.iter().map(|item| item.label()).collect();
    assert_eq!(
        labels,
        [
            "Rata-rata penjualan",
            "Margin per porsi",
            "Pertumbuhan penjualan",
            "Perputaran stok",
            "Biaya produksi per porsi",
            "Risiko basi atau tidak terjual",
        ]
    );
}

#[test]
fn four_criteria_are_benefit_and_the_last_two_are_cost() {
    let kinds: Vec<CriterionKind> = Criterion::ALL.iter().map(|item| item.kind()).collect();
    assert_eq!(
        kinds,
        [
            CriterionKind::Benefit,
            CriterionKind::Benefit,
            CriterionKind::Benefit,
            CriterionKind::Benefit,
            CriterionKind::Cost,
            CriterionKind::Cost,
        ]
    );
}

#[test]
fn production_cost_and_spoilage_risk_are_the_cost_criteria() {
    assert_eq!(Criterion::ProductionCost.kind(), CriterionKind::Cost);
    assert_eq!(Criterion::SpoilageRisk.kind(), CriterionKind::Cost);
}

#[test]
fn indexes_follow_the_declared_order() {
    for (position, criterion) in Criterion::ALL.into_iter().enumerate() {
        assert_eq!(criterion.index(), position);
    }
}

#[test]
fn the_count_matches_the_list_and_codes_are_unique() {
    assert_eq!(Criterion::ALL.len(), CRITERIA_COUNT);
    let mut codes: Vec<&str> = Criterion::ALL.iter().map(|item| item.code()).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), CRITERIA_COUNT);
}
