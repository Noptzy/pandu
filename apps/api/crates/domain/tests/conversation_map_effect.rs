use pandu_domain::area::Profile;
use pandu_domain::conversation::{MapEffect, MapMode};

fn marked(ids: &[i16]) -> MapEffect {
    MapEffect {
        compare: ids.to_vec(),
        ..MapEffect::default()
    }
}

#[test]
fn every_mode_survives_a_round_trip_and_unknown_codes_are_refused() {
    for mode in MapMode::ALL {
        assert_eq!(MapMode::parse(mode.as_str()), Some(mode));
    }
    for code in ["", "KOPI", "satelit"] {
        assert_eq!(MapMode::parse(code), None, "{code}");
    }
    assert_eq!(MapMode::for_profile(Profile::Eatery), MapMode::Eatery);
}

#[test]
fn a_later_map_wins_unless_only_the_earlier_one_points_at_areas() {
    let plain = MapEffect {
        mode: Some(MapMode::Coffee),
        ..MapEffect::default()
    };

    assert_eq!(plain.clone().after(Some(marked(&[1]))), marked(&[1]));
    assert_eq!(marked(&[2]).after(Some(marked(&[1]))), marked(&[2]));
    assert_eq!(plain.clone().after(None), plain);
}

#[test]
fn a_selected_area_counts_as_pointing_and_an_empty_effect_does_not() {
    let selected = MapEffect {
        select: Some(4),
        ..MapEffect::default()
    };

    assert!(selected.points_at_areas());
    assert!(marked(&[1]).points_at_areas());
    assert!(!MapEffect::default().points_at_areas());
}
