use pandu_domain::area::{CrowdPullerKind, FnbCategory};

#[test]
fn every_food_category_round_trips_through_its_code() {
    for category in FnbCategory::ALL {
        assert_eq!(FnbCategory::from_code(category.code()), Some(category));
    }
    assert_eq!(
        FnbCategory::ALL.map(FnbCategory::code),
        ["cafe", "restaurant", "snack"]
    );
}

#[test]
fn every_crowd_puller_kind_round_trips_through_its_code() {
    for kind in CrowdPullerKind::ALL {
        assert_eq!(CrowdPullerKind::from_code(kind.code()), Some(kind));
    }
    assert_eq!(
        CrowdPullerKind::ALL.map(CrowdPullerKind::code),
        ["campus", "office", "mall", "school"]
    );
}

#[test]
fn unknown_empty_and_differently_cased_codes_are_refused() {
    for code in ["", "bar", "Cafe", " cafe", "cafe ", "mall"] {
        assert_eq!(FnbCategory::from_code(code), None, "{code:?}");
    }
    for code in ["", "park", "Mall", " mall", "cafe"] {
        assert_eq!(CrowdPullerKind::from_code(code), None, "{code:?}");
    }
}
