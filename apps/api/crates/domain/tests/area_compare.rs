mod common;

use common::{Fixture, fixtures};
use pandu_domain::area::{
    AreaScore, CompareEntry, FactorKey, FactorReading, Profile, ProfileWeights, compare_areas,
};

const COBLONG_SENTENCE: &str = "Coblong unggul dengan skor 54. Paling kuat di penarik keramaian (100), paling lemah di persaingan (10).";

fn entry_of(row: &Fixture, weights: &ProfileWeights) -> CompareEntry {
    let score = AreaScore::compute(&row.factors, weights);
    CompareEntry::new(&row.name, row.factors, score).expect("seed names are not blank")
}

fn entries(profile: Profile, names: &[&str]) -> Vec<CompareEntry> {
    let rows = fixtures(profile);
    let weights = ProfileWeights::default_for(profile);
    names
        .iter()
        .map(|name| {
            let row = rows
                .iter()
                .find(|row| row.name == *name)
                .expect("area exists in the seed");
            entry_of(row, &weights)
        })
        .collect()
}

fn summary(profile: Profile, names: &[&str]) -> String {
    compare_areas(&entries(profile, names))
        .expect("two or three distinct areas")
        .summary
}

#[test]
fn coffee_trio_gives_the_prototype_sentence() {
    let names = ["Coblong", "Lengkong", "Sukajadi"];
    let result = compare_areas(&entries(Profile::Coffee, &names)).expect("three distinct areas");
    assert_eq!(result.summary, COBLONG_SENTENCE);
    assert_eq!(result.winner_index, 0);
    assert_eq!(result.winner_name, "Coblong");
    assert_eq!(result.winner_score, 54);
    assert_eq!(
        result.strongest,
        FactorReading {
            key: FactorKey::Attractors,
            value: 100
        }
    );
    assert_eq!(
        result.weakest,
        FactorReading {
            key: FactorKey::Competition,
            value: 10
        }
    );
}

#[test]
fn eatery_trio_gives_the_prototype_sentence() {
    let names = ["Coblong", "Lengkong", "Sukajadi"];
    assert_eq!(summary(Profile::Eatery, &names), COBLONG_SENTENCE);
}

#[test]
fn the_winner_does_not_depend_on_the_order_of_the_areas() {
    let names = ["Sukajadi", "Lengkong", "Coblong"];
    let result = compare_areas(&entries(Profile::Coffee, &names)).expect("three distinct areas");
    assert_eq!(result.winner_index, 2);
    assert_eq!(result.summary, COBLONG_SENTENCE);
}

#[test]
fn two_areas_give_the_prototype_sentence() {
    assert_eq!(
        summary(Profile::Coffee, &["Lengkong", "Sukajadi"]),
        "Lengkong unggul dengan skor 48. Paling kuat di penarik keramaian (90), paling lemah di persaingan (7)."
    );
}

#[test]
fn equal_scores_go_to_the_first_listed_area() {
    let cases = [
        (
            ["Cibiru", "Cicendo", "Coblong"],
            "Cibiru unggul dengan skor 54. Paling kuat di kecocokan pelanggan (100), paling lemah di akses (2).",
        ),
        (["Coblong", "Cicendo", "Cibiru"], COBLONG_SENTENCE),
        (
            ["Cicendo", "Coblong", "Cibiru"],
            "Cicendo unggul dengan skor 54. Paling kuat di penarik keramaian (93), paling lemah di kecocokan pelanggan (14).",
        ),
    ];
    for (names, expected) in cases {
        assert_eq!(summary(Profile::Coffee, &names), expected);
    }
}

#[test]
fn tied_factors_of_the_winner_follow_the_prototype_order() {
    assert_eq!(
        summary(Profile::Coffee, &["Kiaracondong", "Cinambo"]),
        "Kiaracondong unggul dengan skor 70. Paling kuat di permintaan (93), paling lemah di daya beli (22)."
    );
    assert_eq!(
        summary(Profile::Coffee, &["Cinambo", "Cidadap", "Antapani"]),
        "Cinambo unggul dengan skor 38. Paling kuat di kecocokan pelanggan (97), paling lemah di permintaan (0)."
    );
}

#[test]
fn the_winner_of_every_pair_matches_the_golden_scores() {
    for profile in Profile::ALL {
        let rows = fixtures(profile);
        let weights = ProfileWeights::default_for(profile);
        for (first, left) in rows.iter().enumerate() {
            for right in &rows[first + 1..] {
                let pair = [entry_of(left, &weights), entry_of(right, &weights)];
                let result = compare_areas(&pair).expect("two distinct areas");
                let (winner, loser) = if result.winner_index == 0 {
                    (left, right)
                } else {
                    (right, left)
                };
                let context = format!("{} ({}) against {}", winner.name, winner.label, loser.name);
                assert!(winner.golden_score >= loser.golden_score, "{context}");
                if winner.golden_score > loser.golden_score {
                    assert!(winner.golden_rank < loser.golden_rank, "{context}");
                } else {
                    assert_eq!(result.winner_index, 0, "{context}");
                }
                assert_eq!(result.winner_score, winner.golden_score, "{context}");
                assert!(result.summary.starts_with(&winner.name), "{context}");
            }
        }
    }
}
