use pandu_application::business::answers::Answers;
use pandu_application::business::{BusinessError, InvalidAnswer};
use pandu_domain::business::{BusinessStage, CustomerSegment, FnbType, PriceRange};
use pandu_testkit::business_world::update_command;

fn invalid(error: BusinessError) -> Vec<InvalidAnswer> {
    match error {
        BusinessError::InvalidInput(issues) => issues,
        other => panic!("expected invalid input, got {other:?}"),
    }
}

#[test]
fn parses_a_complete_set_of_answers() {
    let answers = Answers::parse(&update_command()).unwrap();

    assert_eq!(answers.name.as_str(), "Kopi Senja Baru");
    let profile = answers.profile;
    assert_eq!(profile.stage, Some(BusinessStage::Operating));
    assert_eq!(profile.current_area, Some(12));
    assert_eq!(profile.fnb_type, Some(FnbType::CoffeeShop));
    assert_eq!(profile.price_range, Some(PriceRange::Mid));
    assert_eq!(
        profile
            .customers
            .as_ref()
            .map(std::collections::BTreeSet::len),
        Some(2)
    );
    assert!(profile.is_complete());
}

#[test]
fn a_planning_business_has_no_area_and_may_pick_no_customers() {
    let mut command = update_command();
    command.stage = "baru".to_owned();
    command.area_id = None;
    command.customers.clear();

    let profile = Answers::parse(&command).unwrap().profile;

    assert_eq!(profile.current_area, None);
    assert_eq!(
        profile
            .customers
            .as_ref()
            .map(std::collections::BTreeSet::len),
        Some(0)
    );
    assert!(profile.is_complete());
}

#[test]
fn repeated_customers_collapse_into_one() {
    let mut command = update_command();
    command.customers = vec!["keluarga".to_owned(); 5];

    let profile = Answers::parse(&command).unwrap().profile;

    assert_eq!(
        profile.customers.unwrap().into_iter().collect::<Vec<_>>(),
        vec![CustomerSegment::Families]
    );
}

#[test]
fn an_area_is_required_when_operating_or_expanding_and_refused_when_planning() {
    for stage in ["jalan", "cabang"] {
        let mut command = update_command();
        command.stage = stage.to_owned();
        command.area_id = None;
        assert_eq!(
            invalid(Answers::parse(&command).err().unwrap()),
            vec![InvalidAnswer::AreaRequired],
            "{stage}"
        );
    }
    let mut command = update_command();
    command.stage = "baru".to_owned();
    assert_eq!(
        invalid(Answers::parse(&command).err().unwrap()),
        vec![InvalidAnswer::AreaNotAllowed]
    );
}

#[test]
fn area_numbers_outside_zero_to_32767_are_refused() {
    for area in [-1, i32::MIN, 32_768, i32::MAX] {
        let mut command = update_command();
        command.area_id = Some(area);

        assert_eq!(
            invalid(Answers::parse(&command).err().unwrap()),
            vec![InvalidAnswer::AreaOutOfRange],
            "{area}"
        );
    }
    for area in [0, 1, 30, 32_767] {
        let mut command = update_command();
        command.area_id = Some(area);

        assert!(Answers::parse(&command).is_ok(), "{area}");
    }
}
