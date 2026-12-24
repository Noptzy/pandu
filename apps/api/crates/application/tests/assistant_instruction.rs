use pandu_application::assistant::instruction::instruction;
use pandu_domain::area::Profile;

#[test]
fn an_owner_is_told_that_saving_only_asks_for_approval() {
    let rules = instruction(Profile::Coffee, true);

    assert!(rules.contains("save_watchlist"));
    assert!(rules.contains("permintaan persetujuan"));
    assert!(rules.contains("Kedai kopi"));
}

#[test]
fn a_visitor_is_told_that_nothing_can_be_saved() {
    let rules = instruction(Profile::Eatery, false);

    assert!(!rules.contains("save_watchlist"));
    assert!(rules.contains("belum punya akun"));
    assert!(rules.contains("Warung makan"));
}

#[test]
fn numbers_must_come_from_tools_and_approval_cannot_be_skipped() {
    let rules = instruction(Profile::Coffee, false);

    assert!(rules.contains("harus berasal dari hasil alat"));
    assert!(rules.contains("melewati persetujuan"));
}
