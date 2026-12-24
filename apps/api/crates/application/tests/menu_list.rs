use pandu_application::menu::{ListMenuUseCase, MenuError, MenuListInput, MenuPage};
use pandu_domain::StorageError;
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};

async fn listed(ports: &KitchenPorts, input: MenuListInput) -> Result<MenuPage, MenuError> {
    ListMenuUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1), input)
    .await
}

fn names(page: &MenuPage) -> Vec<&str> {
    page.items
        .iter()
        .map(|view| view.item.fields.name.as_str())
        .collect()
}

fn three_menus() -> KitchenPorts {
    let ports = KitchenPorts::default();
    let business = kitchen_owner(1).business_id;
    let coffee = sample_menu(business, 1, "Kopi Susu");
    let mut bread = sample_menu(business, 2, "Roti Bakar");
    bread.fields.price = 40_000;
    let tea = sample_menu(business, 3, "es teh");
    let stranger = sample_menu(kitchen_owner(2).business_id, 4, "Kopi Tetangga");
    for item in [&coffee, &bread, &tea, &stranger] {
        ports.store.seed_menu(item.clone());
    }
    ports
        .store
        .seed_sale(sample_sale(&coffee, 10, "2026-12-16", 4));
    ports
        .store
        .seed_sale(sample_sale(&coffee, 11, "2026-12-17", 6));
    ports
        .store
        .seed_sale(sample_sale(&tea, 12, "2026-12-17", 2));
    ports
        .store
        .seed_sale(sample_sale(&tea, 13, "2026-01-01", 90));
    ports
}

fn sorted(sort: &str, order: &str) -> MenuListInput {
    MenuListInput {
        sort: Some(sort.to_owned()),
        order: Some(order.to_owned()),
        ..MenuListInput::default()
    }
}

#[tokio::test]
async fn only_this_business_is_listed_with_its_sales_figures() {
    let ports = three_menus();

    let page = listed(&ports, sorted("name", "asc")).await.unwrap();

    assert_eq!(names(&page), ["es teh", "Kopi Susu", "Roti Bakar"]);
    let counts: Vec<u64> = page.items.iter().map(|view| view.sales_count).collect();
    assert_eq!(counts, [2, 2, 0]);
    assert!((page.items[0].daily_sales - 1.0).abs() < 1e-9);
    assert!((page.items[1].daily_sales - 5.0).abs() < 1e-9);
    assert_eq!(page.info.total_items, 3);
}

#[tokio::test]
async fn margin_and_daily_sales_can_order_the_list() {
    let ports = three_menus();

    let margin = listed(&ports, sorted("margin", "desc")).await.unwrap();
    let sales = listed(&ports, sorted("dailySales", "desc")).await.unwrap();

    assert_eq!(names(&margin)[0], "Roti Bakar");
    assert_eq!(names(&sales), ["Kopi Susu", "es teh", "Roti Bakar"]);
}

#[tokio::test]
async fn search_and_category_narrow_the_list_without_minding_case() {
    let ports = three_menus();
    let search = MenuListInput {
        search: Some("  KOPI ".to_owned()),
        ..MenuListInput::default()
    };
    let category = MenuListInput {
        category: Some("makanan".to_owned()),
        ..MenuListInput::default()
    };

    assert_eq!(names(&listed(&ports, search).await.unwrap()), ["Kopi Susu"]);
    assert_eq!(listed(&ports, category).await.unwrap().items.len(), 0);
}

#[tokio::test]
async fn pages_split_the_list_and_say_whether_more_follows() {
    let ports = KitchenPorts::default();
    for number in 1..=11 {
        let name = format!("Menu {number:02}");
        ports
            .store
            .seed_menu(sample_menu(kitchen_owner(1).business_id, number, &name));
    }
    let second = MenuListInput {
        page: Some(2),
        ..sorted("name", "asc")
    };

    let first = listed(&ports, sorted("name", "asc")).await.unwrap();
    let last = listed(&ports, second).await.unwrap();

    assert!(first.info.has_next);
    assert_eq!(first.info.total_pages, 2);
    assert_eq!(names(&last), ["Menu 11"]);
    assert!(!last.info.has_next);
}

#[tokio::test]
async fn an_unreachable_store_is_reported_not_shown_as_empty() {
    let ports = three_menus();
    ports.store.fail_with(StorageError::Unavailable);

    let result = listed(&ports, MenuListInput::default()).await;

    assert_eq!(
        result,
        Err(MenuError::Infrastructure(StorageError::Unavailable))
    );
}
