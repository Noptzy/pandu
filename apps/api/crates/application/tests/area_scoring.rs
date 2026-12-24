use pandu_application::area::scoring::score_areas;
use pandu_domain::StorageError;
use pandu_domain::area::{AreaScore, Profile, ProfileWeights, Verdict, rank_areas};
use pandu_testkit::{area_record, thirty_area_records};

const EQUAL: [i64; 6] = [500_000; 6];

#[test]
fn scores_ranks_and_verdicts_come_from_the_domain() {
    let records = thirty_area_records();
    let weights = ProfileWeights::default_for(Profile::Coffee);
    let scores: Vec<AreaScore> = records
        .iter()
        .map(|record| AreaScore::compute(&record.facts.factors, &weights))
        .collect();
    let expected_ranks = rank_areas(&scores).expect("thirty areas");
    let board = score_areas(Profile::Coffee, records.clone()).expect("valid records");
    assert_eq!(board.len(), 30);
    for area in &board {
        let index = records
            .iter()
            .position(|record| record.id == area.id)
            .expect("area comes from the records");
        assert_eq!(area.score, scores[index].rounded());
        assert_eq!(area.rank, expected_ranks[index]);
        assert_eq!(area.verdict, Verdict::from_score(scores[index]));
    }
}

#[test]
fn the_board_runs_from_rank_one_to_thirty() {
    let board = score_areas(Profile::Eatery, thirty_area_records()).expect("valid records");
    let ranks: Vec<u8> = board.iter().map(|area| area.rank.get()).collect();
    assert_eq!(ranks, (1..=30).collect::<Vec<u8>>());
    assert_eq!(board[0].id, 30);
    assert_eq!(board[29].id, 1);
}

#[test]
fn classes_split_into_five_groups_of_six() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    for class in 0..5 {
        let members = board.iter().filter(|area| area.rank.class() == class);
        assert_eq!(members.count(), 6, "class {class}");
    }
}

#[test]
fn density_is_points_per_square_kilometre_ranked_densest_first() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    let densest = board
        .iter()
        .find(|area| area.density_rank.get() == 1)
        .expect("one area is densest");
    assert_eq!(densest.id, 30);
    assert_eq!(densest.density_per_km2, 32);
    let sparsest = board
        .iter()
        .find(|area| area.density_rank.get() == 30)
        .expect("one area is sparsest");
    assert_eq!(sparsest.id, 1);
    assert_eq!(sparsest.density_per_km2, 3);
}

#[test]
fn the_order_of_the_records_does_not_change_any_rank() {
    let forward = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    let mut reversed_records = thirty_area_records();
    reversed_records.reverse();
    let reversed = score_areas(Profile::Coffee, reversed_records).expect("valid records");
    assert_eq!(forward, reversed);
}

#[test]
fn equal_scores_keep_the_order_the_records_came_in() {
    let records = vec![area_record(7, "Alfa", EQUAL), area_record(3, "Beta", EQUAL)];
    let board = score_areas(Profile::Coffee, records).expect("valid records");
    let ids: Vec<i16> = board.iter().map(|area| area.id).collect();
    assert_eq!(ids, [7, 3]);
    assert_eq!(board[0].rank.get(), 1);
    assert_eq!(board[1].rank.get(), 2);
}

#[test]
fn an_empty_list_gives_an_empty_board() {
    assert_eq!(score_areas(Profile::Coffee, Vec::new()), Ok(Vec::new()));
}

#[test]
fn a_single_area_ranks_first_in_both_rankings() {
    let board =
        score_areas(Profile::Coffee, vec![area_record(1, "Alfa", EQUAL)]).expect("valid records");
    assert_eq!(board[0].rank.get(), 1);
    assert_eq!(board[0].density_rank.get(), 1);
    assert_eq!(board[0].score, 50);
}

#[test]
fn more_than_thirty_areas_is_corrupt_data() {
    let mut records = thirty_area_records();
    records.push(area_record(31, "Kelebihan", EQUAL));
    let error = score_areas(Profile::Coffee, records).expect_err("thirty-one areas");
    assert!(matches!(error, StorageError::Corrupt(_)));
}

#[test]
fn an_area_without_size_is_corrupt_data() {
    let mut empty = area_record(1, "Alfa", EQUAL);
    empty.area_km2_scaled = 0;
    let error = score_areas(Profile::Coffee, vec![empty]).expect_err("zero area");
    assert!(matches!(error, StorageError::Corrupt(_)));
}
