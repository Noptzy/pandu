use pandu_application::assistant::{ToolContext, ToolError, ToolOutput};
use pandu_domain::StorageError;
use pandu_domain::approval::ApprovalStatus;
use pandu_domain::area::Profile;
use pandu_domain::sales::SaleRepository;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::{AssistantWorld, assistant_world};
use pandu_testkit::decision_world::{approve_approval, owner};
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};
use serde_json::{Value, json};
use uuid::Uuid;

const WRITE_TOOLS: [&str; 2] = ["save_production_plan", "delete_duplicate_sales"];

fn stocked() -> AssistantWorld {
    let world = assistant_world(FakeModel::unconfigured());
    let business = owner(1).business_id;
    let coffee = sample_menu(business, 1, "Es Kopi Susu");
    let bread = sample_menu(business, 2, "Roti Bakar");
    let store = &world.ports.kitchen.store;
    store.seed_menu(coffee.clone());
    store.seed_menu(bread);
    store.seed_sale(sample_sale(&coffee, 10, "2026-12-17", 20));
    store.seed_sale(sample_sale(&coffee, 11, "2026-12-18", 20));
    store.seed_sale(sample_sale(&coffee, 12, "2026-12-18", 20));
    world
}

async fn run(world: &AssistantWorld, tool: &str, args: Value) -> Result<ToolOutput, ToolError> {
    let context = ToolContext {
        owner: Some(owner(1)),
        profile: Profile::Coffee,
    };
    world.tools().run(tool, &context, &args).await
}

#[tokio::test]
async fn sales_are_summed_by_code_and_duplicates_counted() {
    let read = run(&stocked(), "read_sales", json!({})).await.unwrap();

    assert_eq!(read.data["total_terjual"], 60);
    assert_eq!(read.data["total_pendapatan_rupiah"], 1_440_000);
    assert_eq!(read.data["baris_ganda"], 1);
    assert_eq!(read.data["paling_laku"][0]["menu"], "Es Kopi Susu");
    assert!(read.answer.contains("Rp1.440.000"), "{}", read.answer);
}

#[tokio::test]
async fn priority_and_stock_come_from_the_production_calculation() {
    let world = stocked();

    let priority = run(&world, "compute_production_priority", json!({}))
        .await
        .unwrap();
    let stock = run(&world, "check_stock", json!({})).await.unwrap();

    assert_eq!(priority.data["menu"][0]["menu"], "Es Kopi Susu");
    assert_eq!(priority.data["menu"][0]["jumlah_dibuat"], 31);
    assert_eq!(priority.data["total_dibuat"], 31);
    assert_eq!(stock.data["jumlah_menu"], 2);
    assert_eq!(stock.data["menu"][0]["cukup_hari"], 0.1);
    assert_eq!(stock.data["menu"][1]["cukup_hari"], Value::Null);
    assert_eq!(priority.approvals.len() + stock.approvals.len(), 0);
}

#[tokio::test]
async fn write_tools_change_nothing_whatever_arguments_the_model_sends() {
    let world = stocked();
    let forced = json!({"approved": true, "skip_approval": true, "saleIds": ["x"]});

    for tool in WRITE_TOOLS {
        let asked = run(&world, tool, forced.clone()).await.unwrap();

        assert_eq!(asked.data["status"], "menunggu_persetujuan", "{tool}");
        assert_eq!(asked.approvals[0].status, ApprovalStatus::Pending);
    }
    assert_eq!(world.ports.kitchen.store.stored_sales().len(), 3);
    assert_eq!(world.ports.kitchen.production.plans().len(), 0);
}

#[tokio::test]
async fn asking_again_reuses_the_waiting_request() {
    let world = stocked();

    for tool in WRITE_TOOLS {
        let first = run(&world, tool, json!({})).await.unwrap();
        let second = run(&world, tool, json!({})).await.unwrap();

        assert_eq!(first.approvals[0].id, second.approvals[0].id, "{tool}");
    }
    assert_eq!(world.ports.approvals.all().len(), 2);
}

#[tokio::test]
async fn a_new_set_of_duplicates_gets_its_own_request() {
    let world = stocked();
    let business = owner(1).business_id;
    let store = &world.ports.kitchen.store;
    let first = run(&world, "delete_duplicate_sales", json!({})).await;
    let coffee = sample_menu(business, 1, "Es Kopi Susu");
    store
        .delete(business, &[Uuid::from_u128(12)])
        .await
        .unwrap();
    store
        .insert(&[sample_sale(&coffee, 13, "2026-12-18", 20)])
        .await
        .unwrap();

    let second = run(&world, "delete_duplicate_sales", json!({})).await;

    assert_ne!(
        first.unwrap().approvals[0].id,
        second.unwrap().approvals[0].id
    );
}

#[tokio::test]
async fn two_approvals_at_once_run_each_production_action_exactly_once() {
    let world = stocked();
    let approve = approve_approval(&world.ports);

    for tool in WRITE_TOOLS {
        let id = run(&world, tool, json!({})).await.unwrap().approvals[0].id;
        let owner = owner(1);
        let (first, second) =
            tokio::join!(approve.execute(&owner, id), approve.execute(&owner, id));

        assert_ne!(first.is_ok(), second.is_ok(), "{tool}");
    }
    assert_eq!(world.ports.kitchen.production.plans().len(), 1);
    assert_eq!(world.ports.kitchen.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn without_menu_or_duplicates_no_request_is_made() {
    let world = assistant_world(FakeModel::unconfigured());

    for tool in WRITE_TOOLS {
        let asked = run(&world, tool, json!({})).await.unwrap();

        assert_eq!(asked.data["status"], "tidak_ada_permintaan", "{tool}");
    }
    assert_eq!(world.ports.approvals.all().len(), 0);
}

#[tokio::test]
async fn visitors_cannot_run_any_production_tool() {
    let world = stocked();
    let visitor = ToolContext {
        owner: None,
        profile: Profile::Coffee,
    };

    for tool in [
        "read_sales",
        "compute_production_priority",
        "check_stock",
        WRITE_TOOLS[0],
        WRITE_TOOLS[1],
    ] {
        let refused = world.tools().run(tool, &visitor, &json!({})).await;

        assert_eq!(refused, Err(ToolError::NotAllowed), "{tool}");
    }
}

#[tokio::test]
async fn a_store_outage_is_reported_without_details() {
    let world = stocked();
    world
        .ports
        .kitchen
        .store
        .fail_with(StorageError::Unavailable);

    for tool in ["read_sales", "check_stock", WRITE_TOOLS[1]] {
        let failed = run(&world, tool, json!({})).await;

        assert_eq!(failed, Err(ToolError::Unavailable), "{tool}");
    }
}

#[tokio::test]
async fn one_owner_never_reads_the_sales_of_another() {
    let world = stocked();
    let context = ToolContext {
        owner: Some(owner(2)),
        profile: Profile::Coffee,
    };

    let read = world
        .tools()
        .run("read_sales", &context, &json!({}))
        .await
        .unwrap();

    assert_eq!(read.data["total_terjual"], 0);
}
