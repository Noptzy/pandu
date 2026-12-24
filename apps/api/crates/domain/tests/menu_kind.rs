use std::str::FromStr;

use pandu_domain::menu::{Category, Unit, UnknownCategory, UnknownUnit};

#[test]
fn every_category_and_unit_reads_back_its_own_code() {
    for category in Category::ALL {
        assert_eq!(Category::from_str(category.as_str()), Ok(category));
    }
    for unit in Unit::ALL {
        assert_eq!(Unit::from_str(unit.as_str()), Ok(unit));
    }
}

#[test]
fn other_spellings_are_refused() {
    for raw in ["", " ", "Minuman", "minuman ", "drink"] {
        assert_eq!(
            Category::from_str(raw),
            Err(UnknownCategory(raw.to_owned()))
        );
    }
    for raw in ["", "Porsi", "liter", "pcs "] {
        assert_eq!(Unit::from_str(raw), Err(UnknownUnit(raw.to_owned())));
    }
}
