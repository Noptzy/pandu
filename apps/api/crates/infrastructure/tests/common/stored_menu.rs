use pandu_domain::menu::MenuItem;
use pandu_domain::menu::MenuRepository;
use pandu_infrastructure::db::repository::SeaOrmMenuRepository;
use pandu_testkit::TestPostgres;
use pandu_testkit::kitchen_world::sample_menu;
use uuid::Uuid;

pub async fn saved_menu(postgres: &TestPostgres, business_id: Uuid, name: &str) -> MenuItem {
    let item = sample_menu(business_id, Uuid::new_v4().as_u128(), name);
    SeaOrmMenuRepository::new(postgres.connection.clone())
        .insert(&item)
        .await
        .expect("the menu is stored");
    item
}
