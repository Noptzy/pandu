#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use account::{postgres, register};
use pandu_infrastructure::db::business_scope::{enter_business, in_business_tx};
use pandu_infrastructure::db::entities::menu_item;
use pandu_testkit::TestPostgres;
use sea_orm::{
    ConnectionTrait, DbErr, EntityTrait, IntoActiveModel, PaginatorTrait, TransactionTrait,
};
use stored_menu::saved_menu;
use uuid::Uuid;

struct World {
    postgres: TestPostgres,
    mine: Uuid,
    theirs: Uuid,
}

async fn world() -> World {
    let postgres = postgres().await;
    let mine = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@warung.id").await;
    saved_menu(&postgres, mine, "Cappuccino").await;
    saved_menu(&postgres, theirs, "Nasi Goreng").await;
    World {
        postgres,
        mine,
        theirs,
    }
}

async fn visible(db: &impl ConnectionTrait) -> u64 {
    menu_item::Entity::find().count(db).await.unwrap()
}

#[tokio::test]
async fn a_query_that_forgets_the_business_sees_nothing() {
    let world = world().await;

    assert_eq!(visible(&world.postgres.connection).await, 0);
    assert_eq!(visible(&world.postgres.admin).await, 2);
}

#[tokio::test]
async fn an_unfiltered_query_sees_only_the_entered_business() {
    let world = world().await;

    let rows = in_business_tx(&world.postgres.connection, world.mine, |tx| async move {
        menu_item::Entity::find().all(tx.as_ref()).await
    })
    .await
    .map_err(|error: DbErr| error)
    .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].business_id, world.mine);
}

#[tokio::test]
async fn writing_for_or_deleting_from_another_business_has_no_effect() {
    let world = world().await;
    let stored = menu_item::Entity::find()
        .all(&world.postgres.admin)
        .await
        .unwrap();
    let theirs = stored
        .into_iter()
        .find(|row| row.business_id == world.theirs)
        .unwrap();
    let smuggled = menu_item::Model {
        id: Uuid::now_v7(),
        name: "Selundupan".to_owned(),
        ..theirs.clone()
    };

    let transaction = world.postgres.connection.begin().await.unwrap();
    enter_business(&transaction, world.mine).await.unwrap();
    let deleted = menu_item::Entity::delete_by_id(theirs.id)
        .exec(&transaction)
        .await
        .unwrap();
    let inserted = menu_item::Entity::insert(smuggled.into_active_model())
        .exec_without_returning(&transaction)
        .await;
    transaction.rollback().await.unwrap();

    assert_eq!(deleted.rows_affected, 0);
    assert!(inserted.is_err());
    assert_eq!(visible(&world.postgres.admin).await, 2);
}

#[tokio::test]
async fn the_business_is_forgotten_when_the_transaction_ends() {
    let world = world().await;

    for _ in 0..8 {
        let transaction = world.postgres.connection.begin().await.unwrap();
        enter_business(&transaction, world.mine).await.unwrap();
        assert_eq!(visible(&transaction).await, 1);
        transaction.commit().await.unwrap();

        assert_eq!(visible(&world.postgres.connection).await, 0);
    }
}
