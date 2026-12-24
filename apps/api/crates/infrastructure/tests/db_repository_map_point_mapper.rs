use pandu_domain::StorageError;
use pandu_domain::area::{CrowdPullerKind, FnbCategory};
use pandu_infrastructure::db::repository::map_point_mapper::{to_crowd_puller, to_fnb_point};
use pandu_infrastructure::db::repository::map_point_rows::{CrowdPullerRow, FnbPointRow};

fn fnb_row(category: &str, name: &str) -> FnbPointRow {
    FnbPointRow {
        category: category.to_owned(),
        name: name.to_owned(),
        lon: 107.61,
        lat: -6.91,
    }
}

fn puller_row(kind: &str, name: &str) -> CrowdPullerRow {
    CrowdPullerRow {
        kind: kind.to_owned(),
        name: name.to_owned(),
        lon: 107.62,
        lat: -6.92,
    }
}

#[test]
fn every_food_category_is_mapped() {
    for category in FnbCategory::ALL {
        let point = to_fnb_point(fnb_row(category.code(), "Kopi")).expect("known category");
        assert_eq!(point.category, category);
        assert_eq!(point.name, "Kopi");
        assert!((point.lon - 107.61).abs() < f64::EPSILON);
        assert!((point.lat + 6.91).abs() < f64::EPSILON);
    }
}

#[test]
fn every_crowd_puller_kind_is_mapped() {
    for kind in CrowdPullerKind::ALL {
        let puller = to_crowd_puller(puller_row(kind.code(), "ITB")).expect("known kind");
        assert_eq!(puller.kind, kind);
        assert_eq!(puller.name, "ITB");
    }
}

#[test]
fn an_empty_name_is_kept_as_it_is() {
    assert_eq!(to_fnb_point(fnb_row("cafe", "")).expect("valid").name, "");
    assert_eq!(
        to_crowd_puller(puller_row("mall", "")).expect("valid").name,
        ""
    );
}

#[test]
fn an_unknown_or_miscased_code_is_corrupt() {
    for code in ["", "bar", "Cafe", "mall"] {
        assert!(matches!(
            to_fnb_point(fnb_row(code, "X")),
            Err(StorageError::Corrupt(_))
        ));
    }
    for code in ["", "park", "Mall", "cafe"] {
        assert!(matches!(
            to_crowd_puller(puller_row(code, "X")),
            Err(StorageError::Corrupt(_))
        ));
    }
}
