use pandu_testkit::TestPostgres;

use crate::support::{
    FIRST_BUSINESS, MENU_ITEM, Menu, SECOND_BUSINESS, insert_menu, insert_sale, rows_in, run,
    two_businesses,
};

async fn with_menu() -> TestPostgres {
    let postgres = two_businesses().await;
    insert_menu(&postgres, &format!("'{MENU_ITEM}'"), Menu::default())
        .await
        .expect("menu");
    postgres
}

#[tokio::test]
async fn a_sale_cannot_point_at_the_menu_of_another_business() {
    let postgres = with_menu().await;

    let stolen = insert_sale(&postgres, SECOND_BUSINESS, MENU_ITEM, 1, 24_000).await;

    assert!(stolen.is_err());
}

#[tokio::test]
async fn empty_quantities_and_negative_revenue_are_refused() {
    let postgres = with_menu().await;

    assert!(
        insert_sale(&postgres, FIRST_BUSINESS, MENU_ITEM, 0, 1)
            .await
            .is_err()
    );
    assert!(
        insert_sale(&postgres, FIRST_BUSINESS, MENU_ITEM, 1, -1)
            .await
            .is_err()
    );
    insert_sale(&postgres, FIRST_BUSINESS, MENU_ITEM, 1, 0)
        .await
        .expect("a free portion is a valid sale");
}

#[tokio::test]
async fn deleting_a_menu_item_removes_its_sales() {
    let postgres = with_menu().await;
    for _ in 0..3 {
        insert_sale(&postgres, FIRST_BUSINESS, MENU_ITEM, 2, 48_000)
            .await
            .expect("identical sales are allowed");
    }

    run(
        &postgres,
        &format!("DELETE FROM menu_item WHERE id = '{MENU_ITEM}'"),
    )
    .await
    .expect("delete");

    assert_eq!(rows_in(&postgres, "sale").await, 0);
}

#[tokio::test]
async fn deleting_the_business_removes_its_menu_and_sales() {
    let postgres = with_menu().await;
    insert_sale(&postgres, FIRST_BUSINESS, MENU_ITEM, 2, 48_000)
        .await
        .expect("sale");

    run(
        &postgres,
        &format!("DELETE FROM business WHERE id = '{FIRST_BUSINESS}'"),
    )
    .await
    .expect("delete");

    assert_eq!(rows_in(&postgres, "sale").await, 0);
    assert_eq!(rows_in(&postgres, "menu_item").await, 0);
}
