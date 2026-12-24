use std::collections::HashSet;

use pandu_domain::ports::TokenGenerator;
use pandu_domain::session::SessionToken;
use pandu_testkit::FakeTokenGenerator;

#[test]
fn issues_distinct_well_formed_tokens_in_order() {
    let generator = FakeTokenGenerator::default();

    let tokens: Vec<_> = (0..50).map(|_| generator.session_token()).collect();

    assert_eq!(tokens[0], FakeTokenGenerator::token(1));
    assert_eq!(tokens[49], FakeTokenGenerator::token(50));
    assert_eq!(
        tokens
            .iter()
            .map(SessionToken::expose)
            .collect::<HashSet<_>>()
            .len(),
        50
    );
    assert!(
        tokens
            .iter()
            .all(|token| SessionToken::parse(token.expose()).is_some())
    );
}

#[test]
fn counts_what_it_issued_across_clones() {
    let generator = FakeTokenGenerator::default();
    let copy = generator.clone();

    generator.session_token();
    copy.session_token();

    assert_eq!(generator.issued(), 2);
}

#[test]
fn reset_tokens_are_well_formed_distinct_and_counted_apart_from_session_tokens() {
    use pandu_domain::user::ResetToken;

    let generator = FakeTokenGenerator::default();

    let first = generator.reset_token();
    let second = generator.reset_token();
    generator.session_token();

    assert_eq!(first, FakeTokenGenerator::reset(1));
    assert_ne!(first, second);
    assert!(ResetToken::parse(first.expose()).is_some());
    assert_eq!(generator.reset_issued(), 2);
    assert_eq!(generator.issued(), 1);
}
