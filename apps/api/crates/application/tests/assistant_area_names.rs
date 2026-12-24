use pandu_application::assistant::area_names::{mentioned, resolve, words};
use pandu_domain::area::{Profile, ScoredArea};
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;

async fn board() -> Vec<ScoredArea> {
    assistant_world(FakeModel::unconfigured())
        .queries()
        .board(Profile::Coffee)
        .await
        .unwrap()
}

fn names(found: &[&ScoredArea]) -> Vec<String> {
    found.iter().map(|area| area.name.clone()).collect()
}

#[tokio::test]
async fn resolves_a_name_despite_case_spacing_and_the_word_kecamatan() {
    let board = board().await;

    for typed in ["coblong", "  COBLONG ", "Kecamatan Coblong", "kec. coblong"] {
        assert_eq!(resolve(typed, &board).unwrap().name, "Coblong", "{typed}");
    }
    assert_eq!(
        resolve("bandung  wetan", &board).unwrap().name,
        "Bandung Wetan"
    );
}

#[tokio::test]
async fn an_unknown_or_partial_name_is_not_guessed() {
    let board = board().await;

    for typed in ["Bandung", "Cob", "Jakarta", "", "Coblong Lengkong"] {
        assert!(resolve(typed, &board).is_none(), "{typed}");
    }
}

#[tokio::test]
async fn finds_every_mentioned_area_once_in_the_order_written() {
    let board = board().await;

    let found = mentioned(
        "Bandingkan Sukajadi, bojongloa kaler dan coblongnya, lalu Sukajadi lagi",
        &board,
    );

    assert_eq!(names(&found), ["Sukajadi", "Bojongloa Kaler", "Coblong"]);
}

#[tokio::test]
async fn words_hidden_inside_other_words_do_not_count() {
    let board = board().await;

    let found = mentioned("Kedai kopi mandiri di Kota Bandung", &board);

    assert_eq!(found, [] as [&pandu_domain::area::ScoredArea; 0]);
}

#[test]
fn words_are_lowercased_and_split_on_punctuation() {
    assert_eq!(words("Kopi,  SENJA!(2)"), ["kopi", "senja", "2"]);
    assert_eq!(words(" ... "), [] as [std::string::String; 0]);
}
