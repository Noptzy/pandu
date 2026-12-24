use pandu_bootstrap::loaders::point_table::PointTable;
use pandu_bootstrap::seed_model::PointSeed;
use pandu_infrastructure::db::entities::{crowd_puller, fnb_point};
use sea_orm::ActiveValue::{NotSet, Set};

fn seed() -> PointSeed {
    PointSeed {
        label: "cafe".to_owned(),
        name: "Kopi Senja".to_owned(),
        lon: 107.6,
        lat: -6.9,
    }
}

#[test]
fn a_label_becomes_the_category_of_a_business_point() {
    let row = <fnb_point::Entity as PointTable>::row(&seed());

    assert_eq!(row.category, Set("cafe".to_owned()));
    assert_eq!((row.lon, row.lat), (Set(107.6), Set(-6.9)));
    assert_eq!(row.id, NotSet);
}

#[test]
fn a_label_becomes_the_kind_of_a_crowd_puller() {
    let row = <crowd_puller::Entity as PointTable>::row(&seed());

    assert_eq!(row.kind, Set("cafe".to_owned()));
    assert_eq!(row.name, Set("Kopi Senja".to_owned()));
    assert_eq!(row.id, NotSet);
}
