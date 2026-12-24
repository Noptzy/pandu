use pandu_application::business::answers::{Answers, MAX_CUSTOMER_ANSWERS};
use pandu_application::business::{BusinessError, InvalidAnswer};
use pandu_testkit::business_world::update_command;

fn invalid(error: BusinessError) -> Vec<InvalidAnswer> {
    match error {
        BusinessError::InvalidInput(issues) => issues,
        other => panic!("expected invalid input, got {other:?}"),
    }
}

#[test]
fn unknown_options_are_named_per_field_and_matching_is_exact() {
    for (stage, kind, price) in [
        ("Baru", "kopi ", "mahal"),
        (" baru", "", ""),
        ("", "Kopi", "MENENGAH"),
    ] {
        let mut command = update_command();
        command.stage = stage.to_owned();
        command.area_id = None;
        command.fnb_type = kind.to_owned();
        command.price_range = price.to_owned();

        let issues = invalid(Answers::parse(&command).err().unwrap());

        assert!(matches!(issues[0], InvalidAnswer::Stage(_)), "{stage:?}");
        assert!(matches!(issues[1], InvalidAnswer::FnbType(_)), "{kind:?}");
        assert!(
            matches!(issues[2], InvalidAnswer::PriceRange(_)),
            "{price:?}"
        );
    }
}

#[test]
fn every_unknown_customer_is_reported() {
    let mut command = update_command();
    command.customers = vec!["mahasiswa".to_owned(), "alien".to_owned(), "🍜".to_owned()];

    let issues = invalid(Answers::parse(&command).err().unwrap());

    assert_eq!(issues.len(), 2);
    assert!(
        issues
            .iter()
            .all(|issue| matches!(issue, InvalidAnswer::Customer(_)))
    );
}

#[test]
fn too_many_customer_answers_are_refused_before_they_are_read() {
    let mut command = update_command();
    command.customers = vec!["alien".to_owned(); MAX_CUSTOMER_ANSWERS + 1];

    assert_eq!(
        invalid(Answers::parse(&command).err().unwrap()),
        vec![InvalidAnswer::TooManyCustomers]
    );
    command.customers = vec!["mahasiswa".to_owned(); MAX_CUSTOMER_ANSWERS];
    assert!(Answers::parse(&command).is_ok());
}

#[test]
fn business_names_follow_the_domain_rules_and_are_trimmed() {
    for name in ["", "   ", "K", "🍜🍜", &"k".repeat(81)] {
        let mut command = update_command();
        command.name = name.to_owned();

        assert!(
            matches!(
                invalid(Answers::parse(&command).err().unwrap()).as_slice(),
                [InvalidAnswer::Name(_)]
            ),
            "{name:?}"
        );
    }
    let mut command = update_command();
    command.name = "  Kedai Kopi ☕ Ñandú  ".to_owned();
    assert_eq!(
        Answers::parse(&command).unwrap().name.as_str(),
        "Kedai Kopi ☕ Ñandú"
    );
}

#[test]
fn everything_wrong_at_once_is_reported_in_form_order() {
    let command = pandu_application::business::UpdateBusinessCommand {
        name: String::new(),
        stage: "x".to_owned(),
        area_id: Some(-5),
        fnb_type: "x".to_owned(),
        customers: vec!["x".to_owned()],
        price_range: "x".to_owned(),
    };

    let issues = invalid(Answers::parse(&command).err().unwrap());

    assert!(matches!(
        issues.as_slice(),
        [
            InvalidAnswer::Name(_),
            InvalidAnswer::Stage(_),
            InvalidAnswer::AreaOutOfRange,
            InvalidAnswer::FnbType(_),
            InvalidAnswer::Customer(_),
            InvalidAnswer::PriceRange(_)
        ]
    ));
}
