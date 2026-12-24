use pandu_domain::user::{RESET_TOKEN_LENGTH, ResetToken};

fn valid() -> String {
    "A".repeat(RESET_TOKEN_LENGTH)
}

#[test]
fn a_forty_three_character_url_safe_token_parses() {
    for raw in [
        valid(),
        "q3Zk0y8mY5nB1cR7vH2sT9wLxA4dE6fGhJ-uIoP_NMw".to_owned(),
        "-".repeat(RESET_TOKEN_LENGTH),
        "_".repeat(RESET_TOKEN_LENGTH),
    ] {
        assert_eq!(ResetToken::parse(&raw).unwrap().expose(), raw);
    }
}

#[test]
fn surrounding_whitespace_from_copying_a_link_is_forgiven() {
    let raw = format!("  {}\r\n", valid());

    assert_eq!(ResetToken::parse(&raw).unwrap().expose(), valid());
}

#[test]
fn anything_else_is_rejected() {
    let long = "A".repeat(RESET_TOKEN_LENGTH + 1);
    let short = "A".repeat(RESET_TOKEN_LENGTH - 1);
    let inner_space = format!("{} {}", "A".repeat(21), "A".repeat(21));
    let padded = format!("{}=", "A".repeat(RESET_TOKEN_LENGTH - 1));
    let accented = format!("{}é", "A".repeat(RESET_TOKEN_LENGTH - 2));
    for raw in [
        "",
        "   ",
        "token",
        long.as_str(),
        short.as_str(),
        inner_space.as_str(),
        padded.as_str(),
        accented.as_str(),
        "../../etc/passwd",
        "%00",
    ] {
        assert!(ResetToken::parse(raw).is_none(), "{raw:?}");
    }
}

#[test]
fn the_token_never_shows_itself_in_debug_output() {
    let token = ResetToken::parse(&valid()).unwrap();

    assert_eq!(format!("{token:?}"), "ResetToken(***)");
    assert!(!format!("{token:?}").contains("AAAA"));
}

#[test]
fn new_keeps_exactly_what_it_is_given() {
    assert_eq!(ResetToken::new("apa-saja".to_owned()).expose(), "apa-saja");
}
