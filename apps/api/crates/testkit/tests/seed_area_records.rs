use pandu_domain::area::Profile;
use pandu_testkit::{golden_scores, seed_area_records};

#[test]
fn the_seed_holds_thirty_areas_for_each_profile() {
    for profile in Profile::ALL {
        assert_eq!(seed_area_records(profile).len(), 30);
        assert_eq!(golden_scores(profile).len(), 30);
    }
}

#[test]
fn ids_run_from_zero_to_twenty_nine_without_gaps() {
    for profile in Profile::ALL {
        let mut ids: Vec<i16> = seed_area_records(profile)
            .iter()
            .map(|record| record.id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, (0..30).collect::<Vec<i16>>());
    }
}

#[test]
fn every_area_has_a_size_a_name_a_confidence_and_something_to_say() {
    for record in seed_area_records(Profile::Coffee) {
        assert!(record.area_km2_scaled > 0, "{}", record.name);
        assert_ne!(record.name, "");
        assert!(!record.facts.confidence.is_empty(), "{}", record.name);
        assert!(
            !record.facts.reasons.is_empty() || !record.facts.risks.is_empty(),
            "{}",
            record.name
        );
    }
}

#[test]
fn golden_ranks_are_a_permutation_of_one_to_thirty() {
    for profile in Profile::ALL {
        let mut ranks: Vec<u8> = golden_scores(profile).iter().map(|row| row.rank).collect();
        ranks.sort_unstable();
        assert_eq!(ranks, (1..=30).collect::<Vec<u8>>());
    }
}

#[test]
fn the_profiles_differ_in_competitors_but_share_the_area_identity() {
    let coffee = seed_area_records(Profile::Coffee);
    let eatery = seed_area_records(Profile::Eatery);
    for (left, right) in coffee.iter().zip(&eatery) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.name, right.name);
        assert_eq!(left.counts, right.counts);
    }
    assert!(
        coffee
            .iter()
            .zip(&eatery)
            .any(|(left, right)| left.facts.competitors != right.facts.competitors)
    );
}
