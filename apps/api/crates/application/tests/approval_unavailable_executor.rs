use chrono::NaiveDate;
use pandu_application::approval::{ActionExecutor, NotYetAvailable};
use pandu_domain::approval::{ApprovalAction, ProductionLine};
use pandu_testkit::FakeUnit;
use uuid::Uuid;

async fn summary(action: &ApprovalAction) -> pandu_domain::approval::ActionSummary {
    ActionExecutor::<FakeUnit>::describe(&NotYetAvailable, Uuid::nil(), action)
        .await
        .unwrap()
}

fn line(quantity: u32) -> ProductionLine {
    ProductionLine {
        menu_item_id: Uuid::from_u128(1),
        quantity,
    }
}

#[tokio::test]
async fn a_production_plan_shows_how_many_menus_and_portions() {
    let action = ApprovalAction::SaveProductionPlan {
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
        lines: vec![line(u32::MAX), line(u32::MAX)],
    };

    let described = summary(&action).await;

    let values: Vec<&str> = described.details.iter().map(|d| d.value.as_str()).collect();
    assert_eq!(values, ["2 menu", "8589934590 porsi"]);
    assert_eq!(described.title, "Pakai rencana produksi");
}

#[tokio::test]
async fn duplicate_removal_names_the_number_of_rows() {
    let action = ApprovalAction::DeleteDuplicateSales {
        sale_ids: vec![Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3)],
    };

    let described = summary(&action).await;

    assert_eq!(described.title, "Hapus 3 baris penjualan ganda");
    assert_eq!(described.details[0].value, "3 baris");
}

#[tokio::test]
async fn no_text_shows_a_function_name() {
    let actions = [
        ApprovalAction::SaveProductionPlan {
            plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
            lines: vec![line(1)],
        },
        ApprovalAction::DeleteDuplicateSales {
            sale_ids: vec![Uuid::nil()],
        },
    ];

    for action in actions {
        let described = summary(&action).await;

        let text = format!("{} {}", described.title, described.description);
        assert!(!text.contains('_'), "{text}");
    }
}
