use chrono::{DateTime, TimeDelta, Utc};
use pandu_application::auth::AuthenticatedOwner;
use pandu_domain::approval::{ActionSummary, Approval, ApprovalAction, ApprovalRecord, Detail};
use pandu_domain::area::Profile;
use pandu_domain::user::{Account, UserRepository};
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_testkit::sample_account;
use sea_orm::DatabaseConnection;
use uuid::Uuid;

pub async fn register(db: &DatabaseConnection, email: &str) -> AuthenticatedOwner {
    let account: Account = sample_account(email, "Kopi Senja");
    SeaOrmUserRepository::new(db.clone())
        .register(&account)
        .await
        .unwrap();
    AuthenticatedOwner {
        user_id: account.user.id(),
        business_id: account.business.id(),
    }
}

pub fn moment(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_000_000, 0).unwrap() + TimeDelta::seconds(seconds)
}

pub fn record(business_id: Uuid, at: DateTime<Utc>) -> ApprovalRecord {
    let action = ApprovalAction::SaveWatchlist {
        area_id: 3,
        profile: Profile::Coffee,
    };
    ApprovalRecord {
        approval: Approval::request(Uuid::new_v4(), business_id, action, at).unwrap(),
        summary: ActionSummary {
            title: "Simpan".to_owned(),
            description: "Menunggu".to_owned(),
            details: vec![Detail {
                label: "Area".to_owned(),
                value: "Coblong".to_owned(),
            }],
        },
        decided_by_name: None,
    }
}
