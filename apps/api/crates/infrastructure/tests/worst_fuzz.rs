use std::collections::HashSet;

use pandu_domain::ports::RateLimit;
use pandu_domain::session::SessionToken;
use pandu_domain::user::Email;
use pandu_infrastructure::auth::lockout_keys::{client_failures_key, client_lock_key};
use pandu_infrastructure::auth::session_codec;
use pandu_infrastructure::auth::session_keys::{session_key, token_digest};
use pandu_infrastructure::auth::valkey_rate_limiter::rate_key;
use pandu_infrastructure::cache::{import_codec, score_codec};
use pandu_infrastructure::email::{encoded_word, quoted_printable};
use pandu_infrastructure::files::{csv_table, xlsx_table, zip_guard};
use pandu_infrastructure::model::gemini_wire::parse_reply;
use pandu_testkit::fuzz::{Fuzz, ROUNDS};

const LIMIT: RateLimit = RateLimit {
    bucket: "login-email",
    max_hits: 5,
    window: std::time::Duration::from_secs(60),
};

fn single_line(key: &str) -> bool {
    key.bytes().all(|byte| byte.is_ascii_graphic())
}

#[test]
fn spreadsheet_parsers_refuse_garbage_without_panicking() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS / 4 {
        let bytes = fuzz.bytes(400);
        let _ = csv_table::read(&bytes);
        let _ = csv_table::read(fuzz.text(60).as_bytes());
        let mut archive = b"PK\x03\x04".to_vec();
        archive.extend_from_slice(&bytes);
        let _ = zip_guard::check(&archive);
        assert!(xlsx_table::read(archive).is_err());
    }
}

#[test]
fn stored_and_provider_payloads_are_refused_when_they_are_garbage() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let text = fuzz.text(30);
        assert!(session_codec::decode(&text).is_err(), "{text:?}");
        assert!(import_codec::decode(&text).is_err(), "{text:?}");
        let _ = score_codec::decode(&text);
        let _ = parse_reply(&fuzz.bytes(200));
        let _ = parse_reply(format!(r#"{{"candidates":[{{"content":{text}}}]}}"#).as_bytes());
    }
}

#[test]
fn keys_never_carry_the_raw_subject_or_collide() {
    let mut fuzz = Fuzz::default();
    let email = Email::parse("rani@kopisenja.id").unwrap();
    let mut subjects = HashSet::new();
    let mut keys = HashSet::new();
    for _ in 0..ROUNDS {
        let subject = fuzz.text(12);
        subjects.insert(subject.clone());
        let digest = token_digest(&SessionToken::new(subject.clone()));
        for key in [
            rate_key(&LIMIT, &subject),
            client_failures_key(&email, &subject),
            client_lock_key(&email, &subject),
            session_key(&digest),
        ] {
            assert!(single_line(&key), "{subject:?}");
            assert!(!key.contains("rani@"), "{key}");
            keys.insert(key);
        }
    }
    assert_eq!(keys.len(), subjects.len() * 4);
}

#[test]
fn mail_encoders_never_let_a_value_start_a_new_header_or_an_overlong_line() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let text = fuzz.text(50);
        let header = encoded_word::encode_header(&text);
        assert!(
            header
                .split("\r\n")
                .enumerate()
                .all(|(index, line)| !line.contains(['\r', '\n'])
                    && (index == 0 || line.starts_with(' '))),
            "{text:?} became {header:?}"
        );
        for line in quoted_printable::encode(&text).split("\r\n") {
            assert!(line.is_ascii() && line.len() <= 76, "{text:?}");
            assert!(!line.contains(['\r', '\n']), "{text:?}");
        }
    }
}
