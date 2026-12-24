use chrono::NaiveDate;
use pandu_application::approval::{
    ActionExecutor, ActionExecutors, ActionFailure, NotYetAvailable,
};
use pandu_domain::approval::{ActionKind, Actor, ApprovalAction, ProductionLine};
use pandu_domain::area::Profile;
use pandu_testkit::{FakeActionExecutor, FakeUnit};
use uuid::Uuid;

fn actions() -> [ApprovalAction; 3] {
    [
        ApprovalAction::SaveWatchlist {
            area_id: 3,
            profile: Profile::Coffee,
        },
        ApprovalAction::SaveProductionPlan {
            plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
            lines: vec![ProductionLine {
                menu_item_id: Uuid::from_u128(1),
                quantity: 4,
            }],
        },
        ApprovalAction::DeleteDuplicateSales {
            sale_ids: vec![Uuid::from_u128(2)],
        },
    ]
}

const ACTOR: Actor = Actor {
    user_id: Uuid::from_u128(1),
    business_id: Uuid::from_u128(2),
};

#[tokio::test]
async fn each_action_reaches_only_its_own_executor() {
    let watchlist = FakeActionExecutor::default();
    let production = FakeActionExecutor::default();
    let duplicates = FakeActionExecutor::default();
    let registry = ActionExecutors {
        save_watchlist: watchlist.clone(),
        save_production_plan: production.clone(),
        delete_duplicate_sales: duplicates.clone(),
    };

    for action in actions() {
        let mut unit = FakeUnit::default();
        registry.execute(&mut unit, ACTOR, &action).await.unwrap();
        unit.commit();
    }

    let [saved, planned, removed] = actions();
    assert_eq!(watchlist.committed(), [saved]);
    assert_eq!(production.committed(), [planned]);
    assert_eq!(duplicates.committed(), [removed]);
}

#[tokio::test]
async fn describing_is_routed_by_kind_too() {
    let registry = ActionExecutors {
        save_watchlist: FakeActionExecutor::default(),
        save_production_plan: NotYetAvailable,
        delete_duplicate_sales: NotYetAvailable,
    };

    for action in actions() {
        let summary = ActionExecutor::<FakeUnit>::describe(&registry, Uuid::nil(), &action)
            .await
            .unwrap();

        let fake = summary.title == format!("Judul {}", action.kind().as_str());
        assert_eq!(fake, action.kind() == ActionKind::SaveWatchlist);
    }
}

#[tokio::test]
async fn an_executor_that_is_not_ready_says_so() {
    let registry = ActionExecutors {
        save_watchlist: NotYetAvailable,
        save_production_plan: NotYetAvailable,
        delete_duplicate_sales: NotYetAvailable,
    };
    let mut unit = FakeUnit::default();

    for action in actions() {
        let outcome = registry.execute(&mut unit, ACTOR, &action).await;

        assert_eq!(
            outcome.unwrap_err(),
            ActionFailure::Unavailable(action.kind())
        );
    }
}
