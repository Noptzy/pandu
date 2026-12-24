use pandu_application::paging::PageError;
use pandu_application::sales::{ListSalesUseCase, RangeIssue, SaleListInput, SalePage, SalesError};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};

fn seeded(days: u32) -> KitchenPorts {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    let other = sample_menu(kitchen_owner(2).business_id, 2, "Latte");
    ports.store.seed_menu(item.clone());
    ports.store.seed_menu(other.clone());
    for day in 1..=days {
        let date = format!("2026-12-{day:02}");
        ports
            .store
            .seed_sale(sample_sale(&item, u128::from(day) + 100, &date, day));
    }
    ports
        .store
        .seed_sale(sample_sale(&other, 999, "2026-12-05", 1));
    ports
}

async fn listed(ports: &KitchenPorts, input: SaleListInput) -> Result<SalePage, SalesError> {
    ListSalesUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1), input)
        .await
}

fn between(from: &str, to: &str) -> SaleListInput {
    SaleListInput {
        from: Some(from.to_owned()),
        to: Some(to.to_owned()),
        ..SaleListInput::default()
    }
}

#[tokio::test]
async fn newest_sales_come_first_and_pages_continue_them() {
    let ports = seeded(12);
    let second = SaleListInput {
        page: Some(2),
        ..SaleListInput::default()
    };

    let first = listed(&ports, SaleListInput::default()).await.unwrap();
    let rest = listed(&ports, second).await.unwrap();

    assert_eq!(first.records.len(), 10);
    assert_eq!(first.records[0].sale.facts.quantity, 12);
    assert!(first.info.has_next);
    assert_eq!(first.info.total_items, 12);
    assert_eq!(rest.records.len(), 2);
    assert!(!rest.info.has_next);
}

#[tokio::test]
async fn the_date_range_includes_both_ends_and_only_this_business() {
    let ports = seeded(12);

    let page = listed(&ports, between("2026-12-05", "2026-12-07"))
        .await
        .unwrap();

    let days: Vec<u32> = page
        .records
        .iter()
        .map(|record| record.sale.facts.quantity)
        .collect();
    assert_eq!(days, [7, 6, 5]);
}

#[tokio::test]
async fn broken_ranges_and_pages_are_refused() {
    let ports = seeded(1);
    let far = SaleListInput {
        page: Some(2_000),
        ..SaleListInput::default()
    };

    for (input, issue) in [
        (between("kemarin", "2026-12-07"), RangeIssue::From),
        (between("2026-12-01", "2026-02-30"), RangeIssue::To),
        (between("2026-12-07", "2026-12-01"), RangeIssue::Order),
        (between("+262000-01-01", "2026-12-01"), RangeIssue::From),
    ] {
        assert_eq!(
            listed(&ports, input).await,
            Err(SalesError::InvalidRange(issue))
        );
    }
    assert_eq!(
        listed(&ports, far).await,
        Err(SalesError::InvalidPage(PageError::TooDeep))
    );
}
