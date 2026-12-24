#[path = "../../testkit/src/fuzz.rs"]
mod fuzz;

use fuzz::{Fuzz, ROUNDS};
use pandu_domain::business::BusinessName;
use pandu_domain::menu::{MenuFields, MenuInput};
use pandu_domain::sales::{parse_date, parse_whole};
use pandu_domain::user::{Email, Password, PersonName};
use pandu_domain::watchlist::WatchlistNote;

fn clean(name: &str) -> bool {
    name == name.trim() && !name.chars().any(char::is_control) && name.chars().count() <= 80
}

#[test]
fn an_accepted_email_is_bounded_single_line_and_stable_when_parsed_again() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let raw = format!("{}@{}.{}", fuzz.text(3), fuzz.text(3), fuzz.text(2));
        let Ok(email) = Email::parse(&raw) else {
            continue;
        };
        assert!(email.as_str().len() <= 254, "{raw:?}");
        assert!(
            email.as_str().bytes().all(|byte| byte.is_ascii_graphic()),
            "{raw:?}"
        );
        assert_eq!(email.as_str().matches('@').count(), 1, "{raw:?}");
        assert_eq!(Email::parse(email.normalized()).unwrap(), email, "{raw:?}");
    }
}

#[test]
fn an_accepted_name_is_trimmed_bounded_and_free_of_control_characters() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let raw = fuzz.text(30);
        if let Ok(person) = PersonName::parse(&raw) {
            assert!(clean(person.as_str()), "{raw:?}");
            assert!(!person.first_name().is_empty(), "{raw:?}");
        }
        if let Ok(business) = BusinessName::parse(&raw) {
            assert!(clean(business.as_str()), "{raw:?}");
        }
        if let Ok(Some(note)) = WatchlistNote::parse(&raw) {
            assert!(!note.as_str().is_empty(), "{raw:?}");
            assert!(note.as_str().chars().count() <= 200, "{raw:?}");
            assert!(!note.as_str().chars().any(char::is_control), "{raw:?}");
        }
        if let Ok(password) = Password::parse(&raw) {
            assert!(
                (12..=128).contains(&password.expose().chars().count()),
                "{raw:?}"
            );
        }
    }
}

#[test]
fn a_parsed_date_or_amount_reads_back_as_itself() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let noise = String::from_utf8_lossy(&fuzz.bytes(12)).into_owned();
        let raw = if fuzz.below(2) == 0 {
            noise
        } else {
            fuzz.text(6)
        };
        if let Some(date) = parse_date(&raw) {
            assert_eq!(parse_date(&date.to_string()), Some(date), "{raw:?}");
        }
        if let Ok(amount) = parse_whole(&raw) {
            assert!((0..1_000_000_000_000_000).contains(&amount), "{raw:?}");
            assert_eq!(parse_whole(&amount.to_string()), Ok(amount), "{raw:?}");
        }
    }
}

#[test]
fn menu_fields_never_panic_and_only_accept_consistent_values() {
    let mut fuzz = Fuzz::default();
    for _ in 0..ROUNDS {
        let extreme = [i64::MIN, -1, 0, 1, 80, i64::MAX];
        let number = |fuzz: &mut Fuzz| Some(extreme[fuzz.below(extreme.len())]);
        let input = MenuInput {
            name: Some(fuzz.text(20)),
            category: Some(fuzz.text(2)),
            price: number(&mut fuzz),
            cost: number(&mut fuzz),
            stock: number(&mut fuzz),
            shelf_life_days: number(&mut fuzz),
            unit: Some(fuzz.text(2)),
        };
        if let Ok(fields) = MenuFields::check(&input) {
            assert!(
                clean(&fields.name) && fields.cost <= fields.price,
                "{input:?}"
            );
        }
    }
}
