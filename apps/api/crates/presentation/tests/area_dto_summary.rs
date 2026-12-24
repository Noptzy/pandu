use pandu_application::area::AreaSummary;
use pandu_application::area::scoring::score_areas;
use pandu_domain::area::{FnbCounts, Profile, ScoredArea};
use pandu_presentation::area::dto::{AreaSummaryResponse, VerdictCode};
use pandu_testkit::thirty_area_records;

fn board() -> Vec<ScoredArea> {
    score_areas(Profile::Coffee, thirty_area_records()).expect("valid records")
}

fn response(area: &ScoredArea) -> AreaSummaryResponse {
    AreaSummaryResponse::from(&AreaSummary::from(area))
}

#[test]
fn the_numbers_are_copied_and_the_label_comes_from_the_domain() {
    let board = board();

    let first = response(&board[0]);

    assert_eq!((first.id, first.name.as_str()), (30, "Area 30"));
    assert_eq!((first.score, first.rank), (58, 1));
    assert_eq!(first.verdict, VerdictCode::NeedsFieldCheck);
    assert_eq!(first.verdict_label, "Perlu cek lapangan");
    assert_eq!((first.density_per_km2, first.density_rank), (32, 1));
    assert!((first.area_km2 - 1.0).abs() < 1e-9);
    assert_eq!((first.counts.cafe, first.counts.total), (30, 32));
}

#[test]
fn the_score_class_runs_from_four_for_the_top_six_down_to_zero_for_the_bottom_six() {
    let board = board();

    let classes: Vec<u8> = board
        .iter()
        .map(|area| response(area).score_class)
        .collect();

    for (position, class) in classes.iter().enumerate() {
        assert_eq!(
            *class,
            4 - u8::try_from(position / 6).unwrap(),
            "rank {}",
            position + 1
        );
    }
}

#[test]
fn the_lowest_area_is_not_promising_with_class_zero() {
    let board = board();

    let last = response(&board[29]);

    assert_eq!((last.rank, last.score_class), (30, 0));
    assert_eq!(last.verdict, VerdictCode::NotPromising);
    assert_eq!(last.verdict_label, "Kurang potensial");
}

#[test]
fn an_area_without_any_business_and_one_with_the_largest_counts_stay_exact() {
    let mut board = board();
    board[0].counts = FnbCounts {
        cafe: 0,
        restaurant: 0,
        snack: 0,
    };
    board[1].counts = FnbCounts {
        cafe: u32::MAX,
        restaurant: u32::MAX,
        snack: u32::MAX,
    };

    let empty = response(&board[0]);
    let crowded = response(&board[1]);

    assert_eq!(empty.counts.total, 0);
    assert_eq!(crowded.counts.total, 3 * u64::from(u32::MAX));
}
