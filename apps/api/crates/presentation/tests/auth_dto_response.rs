use pandu_application::auth::CurrentUser;
use pandu_presentation::auth::dto::{CurrentUserEnvelope, CurrentUserResponse};
use pandu_testkit::sample_account;
use serde_json::json;

fn current() -> CurrentUser {
    CurrentUser::new(&sample_account("rani@kopisenja.id", "Kopi Senja"))
}

#[test]
fn the_shape_is_data_with_user_business_and_onboarded() {
    let current = current();

    let value = serde_json::to_value(CurrentUserEnvelope {
        data: CurrentUserResponse::from(&current),
    })
    .unwrap();

    assert_eq!(
        value,
        json!({"data": {
            "user": {
                "id": current.id,
                "name": "Rani Lestari",
                "firstName": "Rani",
                "email": "rani@kopisenja.id"
            },
            "business": {"id": current.business.id, "name": "Kopi Senja"},
            "onboarded": false
        }})
    );
}

#[test]
fn nothing_secret_can_be_in_the_response() {
    let text = serde_json::to_string(&CurrentUserResponse::from(&current())).unwrap();

    for word in ["hash", "password", "token", "passwordHash"] {
        assert!(
            !text.to_lowercase().contains(&word.to_lowercase()),
            "{word}"
        );
    }
}

#[test]
fn the_accepted_envelope_is_exactly_data_accepted_true() {
    use pandu_presentation::auth::dto::AcceptedEnvelope;

    let value = serde_json::to_value(AcceptedEnvelope::accepted()).unwrap();

    assert_eq!(value, json!({"data": {"accepted": true}}));
}
