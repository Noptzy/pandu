use pandu_application::assistant::tool_args::{
    count, first_name, names, profile, required_names, resolve_all,
};
use pandu_application::assistant::{ToolContext, ToolError};
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use serde_json::json;

const VISITOR: ToolContext = ToolContext {
    owner: None,
    profile: Profile::Eatery,
};

#[test]
fn names_accept_one_text_or_a_list() {
    assert_eq!(names(&json!({}), 3).unwrap(), Vec::<String>::new());
    assert_eq!(
        names(&json!({"kecamatan": "Coblong"}), 3).unwrap(),
        ["Coblong"]
    );
    assert_eq!(
        names(&json!({"kecamatan": ["a", "b"]}), 3).unwrap(),
        ["a", "b"]
    );
}

#[test]
fn bad_name_arguments_are_refused() {
    for args in [
        json!({"kecamatan": 4}),
        json!({"kecamatan": ["a", 4]}),
        json!({"kecamatan": ["a", "b", "c", "d"]}),
    ] {
        assert!(matches!(
            names(&args, 3),
            Err(ToolError::InvalidArguments(_))
        ));
    }
    assert!(required_names(&json!({"kecamatan": []}), 3).is_err());
}

#[test]
fn the_profile_falls_back_to_the_conversation() {
    assert_eq!(profile(&json!({}), &VISITOR).unwrap(), Profile::Eatery);
    assert_eq!(
        profile(&json!({"jenis_usaha": "kopi"}), &VISITOR).unwrap(),
        Profile::Coffee
    );
    assert!(profile(&json!({"jenis_usaha": "coffee"}), &VISITOR).is_err());
    assert!(profile(&json!({"jenis_usaha": 1}), &VISITOR).is_err());
}

#[test]
fn counts_are_clamped_and_long_names_are_cut() {
    assert_eq!(count(&json!({}), 3, 10), 3);
    assert_eq!(count(&json!({"jumlah": 0}), 3, 10), 1);
    assert_eq!(count(&json!({"jumlah": 500}), 3, 10), 10);
    assert_eq!(count(&json!({"jumlah": -2}), 3, 10), 3);
    let long = "x".repeat(200);
    assert_eq!(first_name(&json!({"kecamatan": long})).unwrap().len(), 40);
    assert_eq!(first_name(&json!({})), None);
}

#[tokio::test]
async fn resolves_names_once_and_rejects_the_unknown() {
    let world = assistant_world(FakeModel::unconfigured());
    let board = world.queries().board(Profile::Coffee).await.unwrap();
    let typed = ["coblong".to_owned(), "Coblong".to_owned()];

    let found = resolve_all(&typed, &board).unwrap();
    let missing = resolve_all(&["Menteng".to_owned()], &board);

    assert_eq!(found.len(), 1);
    assert!(missing.unwrap_err().to_string().contains("Menteng"));
}
