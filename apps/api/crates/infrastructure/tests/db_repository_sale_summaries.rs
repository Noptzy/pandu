use pandu_domain::sales::SaleRange;
use pandu_infrastructure::db::repository::sale_summaries::{
    daily_totals, sold_between, totals_by_menu_item,
};
use pandu_testkit::kitchen_world::day;
use sea_orm::{DbBackend, QueryTrait};
use uuid::Uuid;

fn queries() -> [String; 3] {
    let business = Uuid::from_u128(7);
    let range = SaleRange {
        from: day("2026-12-01"),
        to: day("2026-12-17"),
    };
    [
        sold_between(business, range)
            .build(DbBackend::Postgres)
            .to_string(),
        daily_totals(business, range)
            .build(DbBackend::Postgres)
            .to_string(),
        totals_by_menu_item(business)
            .build(DbBackend::Postgres)
            .to_string(),
    ]
}

#[test]
fn every_query_is_scoped_to_one_business() {
    let scope = format!("\"sale\".\"business_id\" = '{}'", Uuid::from_u128(7));

    for query in queries() {
        assert!(query.contains(&scope), "{query}");
    }
}

#[test]
fn both_ends_of_the_range_are_included() {
    let [listed, daily, _] = queries();

    for query in [listed, daily] {
        assert!(
            query.contains("BETWEEN '2026-12-01' AND '2026-12-17'"),
            "{query}"
        );
    }
}
