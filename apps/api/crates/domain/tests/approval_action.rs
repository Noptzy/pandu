use chrono::NaiveDate;
use pandu_domain::approval::{
    ActionError, ActionKind, ApprovalAction, ProductionLine, UnknownActionKind,
};
use pandu_domain::area::Profile;
use uuid::Uuid;

fn line(quantity: u32) -> ProductionLine {
    ProductionLine {
        menu_item_id: Uuid::from_u128(1),
        quantity,
    }
}

fn watchlist() -> ApprovalAction {
    ApprovalAction::SaveWatchlist {
        area_id: 0,
        profile: Profile::Eatery,
    }
}

fn plan(lines: Vec<ProductionLine>) -> ApprovalAction {
    ApprovalAction::SaveProductionPlan {
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
        lines,
    }
}

fn duplicates(count: u128) -> ApprovalAction {
    ApprovalAction::DeleteDuplicateSales {
        sale_ids: (0..count).map(Uuid::from_u128).collect(),
    }
}

#[test]
fn every_action_reports_its_kind() {
    assert_eq!(watchlist().kind(), ActionKind::SaveWatchlist);
    assert_eq!(plan(vec![line(1)]).kind(), ActionKind::SaveProductionPlan);
    assert_eq!(duplicates(1).kind(), ActionKind::DeleteDuplicateSales);
}

#[test]
fn well_formed_actions_pass_validation() {
    assert_eq!(watchlist().validate(), Ok(()));
    assert_eq!(plan(vec![line(1)]).validate(), Ok(()));
    assert_eq!(plan(vec![line(1), line(u32::MAX)]).validate(), Ok(()));
    assert_eq!(duplicates(1).validate(), Ok(()));
    assert_eq!(duplicates(500).validate(), Ok(()));
}

#[test]
fn a_plan_without_lines_is_empty() {
    assert_eq!(plan(vec![]).validate(), Err(ActionError::EmptyPlan));
}

#[test]
fn a_plan_line_with_zero_quantity_is_refused_wherever_it_sits() {
    for lines in [
        vec![line(0)],
        vec![line(0), line(4)],
        vec![line(4), line(0)],
        vec![line(1), line(0), line(3)],
    ] {
        assert_eq!(plan(lines).validate(), Err(ActionError::ZeroQuantity));
    }
}

#[test]
fn deleting_duplicate_sales_needs_at_least_one_sale() {
    assert_eq!(duplicates(0).validate(), Err(ActionError::NoSalesSelected));
}

#[test]
fn kind_names_are_exactly_the_three_gated_tools() {
    let names: Vec<&str> = ActionKind::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(
        names,
        [
            "save_watchlist",
            "save_production_plan",
            "delete_duplicate_sales"
        ]
    );
}

#[test]
fn kind_names_round_trip_for_every_kind() {
    for kind in ActionKind::ALL {
        assert_eq!(kind.as_str().parse::<ActionKind>(), Ok(kind));
    }
}

#[test]
fn unknown_kind_names_are_rejected_with_the_given_text() {
    for name in [
        "",
        "save_menu",
        "Save_Watchlist",
        "save_watchlist\n",
        " save_watchlist",
        "read_sales",
    ] {
        assert_eq!(
            name.parse::<ActionKind>(),
            Err(UnknownActionKind(name.to_owned()))
        );
    }
}

#[test]
fn error_messages_are_plain_indonesian() {
    assert_eq!(
        ActionError::EmptyPlan.to_string(),
        "rencana produksi tidak punya satu pun menu"
    );
    assert_eq!(
        ActionError::ZeroQuantity.to_string(),
        "jumlah produksi tiap menu harus lebih dari nol"
    );
    assert_eq!(
        ActionError::NoSalesSelected.to_string(),
        "tidak ada penjualan yang dipilih untuk dihapus"
    );
    assert_eq!(
        UnknownActionKind("x".to_owned()).to_string(),
        "jenis aksi \"x\" tidak dikenal"
    );
}
