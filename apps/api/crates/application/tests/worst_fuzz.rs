use pandu_application::assistant::intent::{asks_to_save, read_intent, stated_profile};
use pandu_application::assistant::kitchen_intent::kitchen_intent;
use pandu_application::menu::{MenuListInput, MenuSelection};
use pandu_application::watchlist::profile_code::parse_profile_code;
use pandu_domain::session::SessionToken;
use pandu_domain::user::ResetToken;
use pandu_testkit::fuzz::{Fuzz, ROUNDS};

fn url_safe(token: &str) -> bool {
    token.len() == 43
        && token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[test]
fn only_a_forty_three_character_url_safe_token_is_ever_accepted() {
    let mut fuzz = Fuzz::default();
    for round in 0..ROUNDS {
        let raw = if round % 2 == 0 {
            fuzz.text(20)
        } else {
            format!("{}{}", "a".repeat(40 + fuzz.below(3)), fuzz.text(2))
        };
        if let Some(token) = SessionToken::parse(&raw) {
            assert!(url_safe(token.expose()), "{raw:?}");
        }
        if let Some(token) = ResetToken::parse(&raw) {
            assert!(url_safe(token.expose()), "{raw:?}");
        }
    }
}

#[test]
fn free_text_readers_never_panic_on_hostile_messages() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let message = fuzz.text(40);
        let _ = (
            asks_to_save(&message),
            stated_profile(&message),
            kitchen_intent(&message),
            read_intent(&message, &[], &[]),
        );
        if let Some(profile) = parse_profile_code(&message) {
            assert_eq!(parse_profile_code(&message), Some(profile));
        }
    }
}

#[test]
fn a_menu_query_is_either_understood_or_refused_never_a_panic() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let numbers = [None, Some(0), Some(1), Some(10), Some(100), Some(u32::MAX)];
        let input = MenuListInput {
            search: Some(fuzz.text(60)),
            category: Some(fuzz.text(1)).filter(|text| !text.is_empty()),
            sort: Some(fuzz.text(1)).filter(|text| !text.is_empty()),
            order: Some(fuzz.text(1)).filter(|text| !text.is_empty()),
            page: numbers[fuzz.below(numbers.len())],
            page_size: numbers[fuzz.below(numbers.len())],
        };
        if let Ok(selection) = MenuSelection::parse(&input) {
            assert!(selection.apply(Vec::new()).items.is_empty(), "{input:?}");
        }
    }
}
