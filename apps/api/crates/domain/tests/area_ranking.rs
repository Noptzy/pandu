use pandu_domain::area::{AreaScore, FactorSet, ProfileWeights, Rank, RankError, rank_areas};

fn weights() -> ProfileWeights {
    ProfileWeights::new([100, 0, 0, 0, 0, 0]).expect("total is one hundred")
}

fn scored_scaled(demand: i64, competition: i64) -> AreaScore {
    let factors = FactorSet::from_scaled([demand, 0, 0, competition, 0, 0]).expect("inside range");
    AreaScore::compute(&factors, &weights())
}

fn scored(demand: i64, competition: i64) -> AreaScore {
    scored_scaled(demand * 10_000, competition * 10_000)
}

fn ranks_of(scores: &[AreaScore]) -> Vec<u8> {
    rank_areas(scores)
        .expect("within the limit")
        .into_iter()
        .map(Rank::get)
        .collect()
}

#[test]
fn higher_scores_get_lower_rank_numbers() {
    let scores = [scored(10, 0), scored(90, 0), scored(50, 0)];
    assert_eq!(ranks_of(&scores), [3, 1, 2]);
}

#[test]
fn thirty_areas_receive_each_rank_once() {
    let scores: Vec<AreaScore> = (0..30).map(|value| scored(value * 3, 0)).collect();
    let mut ranks = ranks_of(&scores);
    ranks.sort_unstable();
    assert_eq!(ranks, (1..=30).collect::<Vec<u8>>());
}

#[test]
fn all_equal_scores_rank_by_input_order() {
    let scores: Vec<AreaScore> = (0..30).map(|_| scored(40, 40)).collect();
    assert_eq!(ranks_of(&scores), (1..=30).collect::<Vec<u8>>());
}

#[test]
fn ranking_the_same_input_twice_gives_the_same_result() {
    let scores: Vec<AreaScore> = (0..30)
        .map(|value| scored(value % 4 * 10, value % 3 * 10))
        .collect();
    assert_eq!(ranks_of(&scores), ranks_of(&scores));
}

#[test]
fn equal_scores_favour_the_area_with_less_competition() {
    let scores = [scored(60, 10), scored(60, 90), scored(60, 50)];
    assert_eq!(ranks_of(&scores), [3, 1, 2]);
}

#[test]
fn equal_score_and_competition_fall_back_to_input_order() {
    let scores = [scored(60, 30), scored(70, 30), scored(60, 30)];
    assert_eq!(ranks_of(&scores), [2, 1, 3]);
}

#[test]
fn a_higher_score_beats_a_better_tie_break() {
    let scores = [scored(61, 0), scored(60, 100)];
    assert_eq!(ranks_of(&scores), [1, 2]);
}

#[test]
fn the_smallest_exact_difference_decides_the_order() {
    let scores = [scored_scaled(600_000, 0), scored_scaled(600_001, 0)];
    assert_eq!(ranks_of(&scores), [2, 1]);
}

#[test]
fn no_areas_give_no_ranks() {
    assert_eq!(rank_areas(&[]), Ok(Vec::new()));
}

#[test]
fn a_single_area_is_rank_one() {
    assert_eq!(ranks_of(&[scored(0, 0)]), [1]);
}

#[test]
fn more_than_thirty_areas_are_rejected() {
    let scores: Vec<AreaScore> = (0..31).map(|_| scored(10, 10)).collect();
    assert_eq!(rank_areas(&scores), Err(RankError::TooManyAreas(31)));
}

#[test]
fn rank_numbers_outside_one_to_thirty_are_rejected() {
    for value in [0, 31, 255, 256, usize::MAX] {
        assert_eq!(Rank::new(value), Err(RankError::OutOfRange(value)));
    }
    assert_eq!(Rank::new(1).map(Rank::get), Ok(1));
    assert_eq!(Rank::new(30).map(Rank::get), Ok(30));
}

#[test]
fn class_boundaries_fall_between_rank_six_and_seven() {
    let class_of = |value| Rank::new(value).expect("valid rank").class();
    assert_eq!((class_of(1), class_of(6), class_of(7)), (4, 4, 3));
    assert_eq!((class_of(12), class_of(13)), (3, 2));
    assert_eq!((class_of(18), class_of(19)), (2, 1));
    assert_eq!((class_of(24), class_of(25), class_of(30)), (1, 0, 0));
}

#[test]
fn every_class_holds_exactly_six_ranks() {
    let mut counts = [0; 5];
    for value in 1..=30 {
        counts[usize::from(Rank::new(value).expect("valid rank").class())] += 1;
    }
    assert_eq!(counts, [6; 5]);
}

#[test]
fn error_messages_are_plain_indonesian() {
    assert_eq!(
        RankError::OutOfRange(31).to_string(),
        "peringkat 31 di luar 1 sampai 30"
    );
    assert_eq!(
        RankError::TooManyAreas(31).to_string(),
        "31 area melebihi batas 30 area"
    );
}
