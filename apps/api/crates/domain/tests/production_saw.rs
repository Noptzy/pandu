use pandu_domain::production::{Preset, Ranked, Ratings, rank};

const MENU: [(&str, [f64; 6]); 8] = [
    ("Es Kopi Susu", [1.0, 1.0, 0.91, 0.567, 0.92, 1.0]),
    ("Rice Bowl Ayam", [0.86, 0.62, 0.74, 0.6, 0.55, 0.8]),
    ("Seblak", [0.7, 0.55, 0.52, 0.66, 0.6, 0.4]),
    ("Es Kopi Aren", [0.55, 0.6, 0.29, 0.4, 0.85, 0.9]),
    ("Pisang Goreng Keju", [0.5, 0.7, 0.45, 0.55, 0.65, 0.35]),
    ("Croffle", [0.45, 0.75, 0.5, 0.5, 0.5, 0.4]),
    ("Dimsum Ayam", [0.62, 0.52, 0.4, 0.3, 0.6, 0.4]),
    ("Dessert Box", [0.3, 0.65, 0.32, 0.35, 0.4, 0.5]),
];

const BEST_SELLING_SCORES: [&str; 8] = [
    "0.9130499999999999",
    "0.7394999999999999",
    "0.6005",
    "0.5329999999999999",
    "0.52",
    "0.51",
    "0.49000000000000005",
    "0.389",
];
const PROFIT_SCORES: [&str; 8] = [
    "0.9357",
    "0.6855",
    "0.6064999999999999",
    "0.5805",
    "0.5775",
    "0.5675",
    "0.506",
    "0.4645",
];
const CAPITAL_SCORES: [&str; 8] = [
    "0.8707500000000001",
    "0.6885000000000001",
    "0.609",
    "0.5744999999999999",
    "0.53",
    "0.51",
    "0.456",
    "0.42200000000000004",
];

fn menu_ratings() -> Vec<Ratings> {
    MENU.iter()
        .map(|(_, values)| Ratings::new(*values).expect("sample ratings are inside 0 and 1"))
        .collect()
}

fn ranked_for(preset: Preset) -> Vec<Ranked> {
    rank(&preset.weights(), &menu_ratings())
}

fn order(ranked: &[Ranked]) -> Vec<usize> {
    ranked.iter().map(|item| item.index).collect()
}

fn scores(ranked: &[Ranked]) -> Vec<String> {
    ranked.iter().map(|item| item.score.to_string()).collect()
}

#[test]
fn es_kopi_susu_ranks_first_with_the_best_selling_preset() {
    let ranked = ranked_for(Preset::BestSelling);
    assert_eq!(MENU[ranked[0].index].0, "Es Kopi Susu");
    assert_eq!(ranked[0].rank, 1);
}

#[test]
fn best_selling_order_and_scores_match_the_prototype_exactly() {
    let ranked = ranked_for(Preset::BestSelling);
    assert_eq!(order(&ranked), [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(scores(&ranked), BEST_SELLING_SCORES);
}

#[test]
fn profit_order_and_scores_match_the_prototype_exactly() {
    let ranked = ranked_for(Preset::Profit);
    assert_eq!(order(&ranked), [0, 1, 3, 2, 4, 5, 6, 7]);
    assert_eq!(scores(&ranked), PROFIT_SCORES);
}

#[test]
fn capital_efficiency_order_and_scores_match_the_prototype_exactly() {
    let ranked = ranked_for(Preset::CapitalEfficiency);
    assert_eq!(order(&ranked), [0, 1, 3, 2, 4, 5, 6, 7]);
    assert_eq!(scores(&ranked), CAPITAL_SCORES);
}

#[test]
fn scores_round_to_two_places_like_the_prototype_text() {
    let ranked = ranked_for(Preset::BestSelling);
    let shown: Vec<String> = ranked
        .iter()
        .map(|item| format!("{:.2}", item.score))
        .collect();
    assert_eq!(
        shown,
        [
            "0.91", "0.74", "0.60", "0.53", "0.52", "0.51", "0.49", "0.39"
        ]
    );
}

#[test]
fn contributions_of_the_leader_are_each_rating_times_weight_over_one_hundred() {
    let ranked = ranked_for(Preset::BestSelling);
    let parts: Vec<String> = ranked[0].contributions.iter().map(f64::to_string).collect();
    assert_eq!(
        parts,
        [
            "0.35",
            "0.15",
            "0.182",
            "0.08504999999999999",
            "0.046000000000000006",
            "0.1"
        ]
    );
}

#[test]
fn contributions_of_the_last_menu_match_the_prototype_exactly() {
    let ranked = ranked_for(Preset::Profit);
    let parts: Vec<String> = ranked[7].contributions.iter().map(f64::to_string).collect();
    assert_eq!(parts, ["0.06", "0.2275", "0.032", "0.035", "0.06", "0.05"]);
}

#[test]
fn contributions_shown_to_three_places_match_the_prototype() {
    let ranked = ranked_for(Preset::CapitalEfficiency);
    let shown: Vec<String> = ranked[0]
        .contributions
        .iter()
        .map(|part| format!("{part:.3}"))
        .collect();
    assert_eq!(
        shown,
        ["0.150", "0.150", "0.091", "0.142", "0.138", "0.200"]
    );
}

#[test]
fn the_score_is_the_sum_of_its_contributions() {
    for preset in Preset::ALL {
        for item in ranked_for(preset) {
            let sum: f64 = item.contributions.iter().sum();
            assert_eq!(sum.to_bits(), item.score.to_bits());
        }
    }
}

#[test]
fn ranks_count_up_from_one_in_list_order() {
    let ranks: Vec<usize> = ranked_for(Preset::Profit)
        .iter()
        .map(|item| item.rank)
        .collect();
    assert_eq!(ranks, [1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn ties_keep_the_original_menu_order_and_still_get_distinct_ranks() {
    let same = Ratings::new([0.5; 6]).expect("inside range");
    let better = Ratings::new([0.9; 6]).expect("inside range");
    let ranked = rank(&Preset::BestSelling.weights(), &[same, better, same, same]);
    assert_eq!(order(&ranked), [1, 0, 2, 3]);
    let ranks: Vec<usize> = ranked.iter().map(|item| item.rank).collect();
    assert_eq!(ranks, [1, 2, 3, 4]);
}
