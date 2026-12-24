use pandu_application::auth::registration_input::RegistrationInput;
use pandu_application::auth::{AuthError, InvalidInput, RegisterCommand};

fn command() -> RegisterCommand {
    RegisterCommand {
        name: "  Rani Lestari ".to_owned(),
        email: " Rani@Kopi.ID ".to_owned(),
        password: "kata-sandi-panjang".to_owned(),
        business_name: " Kopi Senja ".to_owned(),
        client_ip: "203.0.113.7".to_owned(),
    }
}

#[test]
fn trims_names_and_email_but_never_the_password() {
    let mut raw = command();
    raw.password = "  kata sandi panjang  ".to_owned();

    let input = RegistrationInput::parse(&raw).unwrap();

    assert_eq!(input.name.as_str(), "Rani Lestari");
    assert_eq!(input.email.as_str(), "Rani@Kopi.ID");
    assert_eq!(input.email.normalized(), "rani@kopi.id");
    assert_eq!(input.business_name.as_str(), "Kopi Senja");
    assert_eq!(input.password.expose(), "  kata sandi panjang  ");
}

#[test]
fn reports_every_problem_in_the_order_of_the_form() {
    let raw = RegisterCommand {
        name: String::new(),
        email: String::new(),
        password: String::new(),
        business_name: String::new(),
        client_ip: String::new(),
    };

    let Err(AuthError::InvalidInput(issues)) = RegistrationInput::parse(&raw) else {
        panic!("expected invalid input");
    };

    assert!(matches!(
        issues.as_slice(),
        [
            InvalidInput::Name(_),
            InvalidInput::Email(_),
            InvalidInput::Password(_),
            InvalidInput::BusinessName(_)
        ]
    ));
}

#[test]
fn reports_only_the_fields_that_are_wrong() {
    let mut raw = command();
    raw.email = "bukan-email".to_owned();

    let Err(AuthError::InvalidInput(issues)) = RegistrationInput::parse(&raw) else {
        panic!("expected invalid input");
    };

    assert_eq!(issues.len(), 1);
    assert!(matches!(issues[0], InvalidInput::Email(_)));
}
