use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

use crate::support::{
    FIRST_BUSINESS, Menu, SECOND_BUSINESS, insert_menu, rows_in, run, table_exists, two_businesses,
};

const NEW_ID: &str = "gen_random_uuid()";

#[tokio::test]
async fn migrates_every_kitchen_table_down_and_up_again() {
    let postgres = two_businesses().await;
    let tables = ["menu_item", "sale", "production_weight", "production_plan"];

    Migrator::down(&postgres.admin, None)
        .await
        .expect("down succeeds");
    for table in tables {
        assert!(!table_exists(&postgres, table).await, "{table}");
    }
    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");
    for table in tables {
        assert!(table_exists(&postgres, table).await, "{table}");
    }
}

#[tokio::test]
async fn a_name_is_unique_per_business_whatever_its_letter_case() {
    let postgres = two_businesses().await;
    insert_menu(&postgres, NEW_ID, Menu::default())
        .await
        .expect("first");

    let shouted = Menu {
        name: "CAPPUCCINO",
        ..Menu::default()
    };
    let elsewhere = Menu {
        business: SECOND_BUSINESS,
        ..Menu::default()
    };

    assert!(insert_menu(&postgres, NEW_ID, shouted).await.is_err());
    insert_menu(&postgres, NEW_ID, elsewhere)
        .await
        .expect("another business may use the name");
}

#[tokio::test]
async fn impossible_values_are_refused_by_the_database() {
    let postgres = two_businesses().await;
    let broken = [
        Menu {
            price: 0,
            ..Menu::default()
        },
        Menu {
            cost: 0,
            ..Menu::default()
        },
        Menu {
            cost: 24_001,
            ..Menu::default()
        },
        Menu {
            stock: -1,
            ..Menu::default()
        },
        Menu {
            shelf_life_days: 0,
            ..Menu::default()
        },
        Menu {
            category: "barang",
            ..Menu::default()
        },
        Menu {
            unit: "liter",
            ..Menu::default()
        },
    ];

    for (index, menu) in broken.into_iter().enumerate() {
        assert!(
            insert_menu(&postgres, NEW_ID, menu).await.is_err(),
            "row {index}"
        );
    }
    assert_eq!(rows_in(&postgres, "menu_item").await, 0);
}

#[tokio::test]
async fn deleting_the_business_removes_only_its_menu() {
    let postgres = two_businesses().await;
    for business in [FIRST_BUSINESS, SECOND_BUSINESS] {
        let menu = Menu {
            business,
            ..Menu::default()
        };
        insert_menu(&postgres, NEW_ID, menu).await.expect("menu");
    }

    run(
        &postgres,
        &format!("DELETE FROM business WHERE id = '{FIRST_BUSINESS}'"),
    )
    .await
    .expect("delete");

    assert_eq!(rows_in(&postgres, "menu_item").await, 1);
}
