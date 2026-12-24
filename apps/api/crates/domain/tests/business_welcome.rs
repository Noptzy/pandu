use std::collections::HashSet;
use std::str::FromStr;

use pandu_domain::business::{
    BusinessStage, CustomerSegment, FnbType, PriceRange, UnknownWelcomeOption,
};

#[test]
fn stage_keys_match_the_prototype() {
    let keys: Vec<&str> = BusinessStage::ALL
        .iter()
        .map(|stage| stage.as_str())
        .collect();
    assert_eq!(keys, ["baru", "jalan", "cabang"]);
}

#[test]
fn fnb_type_keys_match_the_prototype() {
    let keys: Vec<&str> = FnbType::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(
        keys,
        ["kopi", "makan", "minuman", "roti", "camilan", "online"]
    );
}

#[test]
fn customer_segment_keys_cover_the_four_prototype_choices() {
    let keys: Vec<&str> = CustomerSegment::ALL
        .iter()
        .map(|segment| segment.as_str())
        .collect();
    assert_eq!(
        keys,
        ["mahasiswa", "pekerja_kantor", "keluarga", "wisatawan"]
    );
}

#[test]
fn price_range_keys_match_the_prototype_tiers() {
    let keys: Vec<&str> = PriceRange::ALL.iter().map(|range| range.as_str()).collect();
    assert_eq!(keys, ["ekonomis", "menengah", "premium"]);
}

#[test]
fn every_key_round_trips() {
    for stage in BusinessStage::ALL {
        assert_eq!(BusinessStage::from_str(stage.as_str()), Ok(*stage));
    }
    for kind in FnbType::ALL {
        assert_eq!(FnbType::from_str(kind.as_str()), Ok(*kind));
    }
    for segment in CustomerSegment::ALL {
        assert_eq!(CustomerSegment::from_str(segment.as_str()), Ok(*segment));
    }
    for range in PriceRange::ALL {
        assert_eq!(PriceRange::from_str(range.as_str()), Ok(*range));
    }
}

#[test]
fn keys_are_unique_within_each_enum() {
    let stages: HashSet<_> = BusinessStage::ALL
        .iter()
        .map(|option| option.as_str())
        .collect();
    let kinds: HashSet<_> = FnbType::ALL.iter().map(|option| option.as_str()).collect();
    let segments: HashSet<_> = CustomerSegment::ALL
        .iter()
        .map(|option| option.as_str())
        .collect();
    let ranges: HashSet<_> = PriceRange::ALL
        .iter()
        .map(|option| option.as_str())
        .collect();
    assert_eq!(stages.len(), BusinessStage::ALL.len());
    assert_eq!(kinds.len(), FnbType::ALL.len());
    assert_eq!(segments.len(), CustomerSegment::ALL.len());
    assert_eq!(ranges.len(), PriceRange::ALL.len());
}

#[test]
fn unknown_keys_are_rejected_with_the_offending_value() {
    let error = BusinessStage::from_str("tutup").unwrap_err();
    assert_eq!(
        error,
        UnknownWelcomeOption {
            kind: "tahap usaha",
            value: "tutup".to_owned()
        }
    );
    assert_eq!(error.to_string(), "tahap usaha \"tutup\" tidak dikenal");
}

#[test]
fn parsing_is_exact_so_case_spaces_labels_and_empty_are_rejected() {
    for raw in [
        "",
        " ",
        "Baru",
        "BARU",
        " baru",
        "baru ",
        "Baru mau buka",
        "Pekerja kantor",
    ] {
        assert!(BusinessStage::from_str(raw).is_err(), "{raw:?}");
        assert!(CustomerSegment::from_str(raw).is_err(), "{raw:?}");
    }
    for raw in ["", "Menengah", "MENENGAH", " premium", "premium\n"] {
        assert!(PriceRange::from_str(raw).is_err(), "{raw:?}");
    }
    for raw in ["", "Kopi", "kedai kopi", "kopi\0", "warung makan"] {
        assert!(FnbType::from_str(raw).is_err(), "{raw:?}");
    }
}

#[test]
fn a_key_of_one_enum_is_not_accepted_by_another() {
    assert!(BusinessStage::from_str("kopi").is_err());
    assert!(FnbType::from_str("baru").is_err());
    assert!(PriceRange::from_str("mahasiswa").is_err());
    assert!(CustomerSegment::from_str("premium").is_err());
}

#[test]
fn each_enum_names_itself_in_its_error() {
    assert_eq!(FnbType::from_str("x").unwrap_err().kind, "jenis usaha");
    assert_eq!(
        CustomerSegment::from_str("x").unwrap_err().kind,
        "pelanggan"
    );
    assert_eq!(PriceRange::from_str("x").unwrap_err().kind, "kisaran harga");
}
