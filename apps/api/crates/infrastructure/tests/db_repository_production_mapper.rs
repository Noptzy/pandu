use chrono::{DateTime, NaiveDate, Utc};
use pandu_domain::StorageError;
use pandu_domain::menu::Unit;
use pandu_domain::production::{PlanLine, Preset, ProductionPlan, WeightSetting, Weights};
use pandu_infrastructure::db::entities::{production_plan, production_weight};
use pandu_infrastructure::db::repository::production_mapper::{
    plan_active_model, to_plan, to_setting, weight_active_model,
};
use serde_json::json;
use uuid::Uuid;

fn at() -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_000_000, 0).unwrap()
}

fn weight_model(preset: &str, jual: i16) -> production_weight::Model {
    production_weight::Model {
        business_id: Uuid::from_u128(1),
        preset: preset.to_owned(),
        jual,
        margin: 20,
        tumbuh: 10,
        putar: 10,
        biaya: 5,
        basi: 5,
        updated_at: at().fixed_offset(),
    }
}

#[test]
fn presets_follow_their_name_and_custom_follows_the_columns() {
    let preset = to_setting(&weight_model("untung", 1)).unwrap();
    let custom = to_setting(&weight_model("custom", 50)).unwrap();

    assert_eq!(preset, WeightSetting::Preset(Preset::Profit));
    assert_eq!(
        custom,
        WeightSetting::Custom(Weights::new([50, 20, 10, 10, 5, 5]).unwrap())
    );
    let written = weight_active_model(Uuid::from_u128(1), &custom, at()).unwrap();
    assert_eq!((written.jual.unwrap(), written.basi.unwrap()), (50, 5));
}

#[test]
fn an_unknown_preset_or_a_broken_total_is_corrupt() {
    for model in [weight_model("laris", 50), weight_model("custom", 49)] {
        assert!(matches!(to_setting(&model), Err(StorageError::Corrupt(_))));
    }
}

#[test]
fn a_plan_survives_a_round_trip_and_bad_lines_are_corrupt() {
    let plan = ProductionPlan {
        id: Uuid::from_u128(5),
        business_id: Uuid::from_u128(1),
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).unwrap(),
        approved_at: at(),
        lines: vec![PlanLine {
            menu_item_id: Uuid::from_u128(2),
            name: "Latte".to_owned(),
            unit: Unit::Glass,
            quantity: 12,
        }],
    };
    let written = plan_active_model(&plan).unwrap();
    let model = production_plan::Model {
        id: plan.id,
        business_id: plan.business_id,
        plan_date: plan.plan_date,
        lines: written.lines.unwrap(),
        approved_at: at().fixed_offset(),
    };

    assert_eq!(model.lines[0]["menuItemId"], json!(Uuid::from_u128(2)));
    assert_eq!(to_plan(model.clone()), Ok(plan));
    let broken = production_plan::Model {
        lines: json!([{"name": "Latte"}]),
        ..model
    };
    assert!(matches!(to_plan(broken), Err(StorageError::Corrupt(_))));
}
