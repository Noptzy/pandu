use chrono::TimeDelta;
use pandu_application::production::GetPlanUseCase;
use pandu_domain::ports::Clock;
use pandu_domain::production::ProductionPlan;
use pandu_testkit::kitchen_world::{KitchenPorts, day, kitchen_owner};
use uuid::Uuid;

#[tokio::test]
async fn the_latest_approved_plan_of_this_business_is_returned() {
    let ports = KitchenPorts::default();
    let get = GetPlanUseCase::new(ports.production.clone());
    let plan = |id: u128, owner: u128, minutes: i64| ProductionPlan {
        id: Uuid::from_u128(id),
        business_id: kitchen_owner(owner).business_id,
        plan_date: day("2026-12-19"),
        approved_at: ports.clock.now() + TimeDelta::minutes(minutes),
        lines: Vec::new(),
    };

    assert_eq!(get.execute(&kitchen_owner(1)).await, Ok(None));
    for found in [plan(1, 1, 5), plan(2, 1, 1), plan(3, 2, 9)] {
        ports.production.seed_plan(found);
    }

    let latest = get.execute(&kitchen_owner(1)).await.unwrap().unwrap();
    assert_eq!(latest.id, Uuid::from_u128(1));
}
