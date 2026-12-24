use pandu_domain::user::UserRepository;
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_testkit::{TestPostgres, sample_account, start_postgres};
use uuid::Uuid;

pub async fn postgres() -> TestPostgres {
    start_postgres().await.expect("postgres container starts")
}

pub async fn register(postgres: &TestPostgres, email: &str) -> Uuid {
    let account = sample_account(email, "Kopi Senja");
    SeaOrmUserRepository::new(postgres.connection.clone())
        .register(&account)
        .await
        .expect("the account is registered");
    account.business.id()
}
