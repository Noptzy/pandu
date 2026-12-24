use pandu_application::assistant::gathered::Gathered;
use pandu_application::assistant::{MapEffect, MapMode, ToolOutput};
use pandu_domain::conversation::PlanRow;
use pandu_domain::menu::Unit;

fn row(name: &str) -> PlanRow {
    PlanRow {
        name: name.to_owned(),
        unit: Unit::Glass,
        stock: 1,
        daily_sales: 2.0,
        quantity: 3,
    }
}

#[test]
fn a_plain_map_never_hides_the_areas_already_marked() {
    let mut gathered = Gathered::default();
    let marked = MapEffect {
        compare: vec![2, 5],
        ..MapEffect::default()
    };
    let plain = MapEffect {
        mode: Some(MapMode::Density),
        ..MapEffect::default()
    };

    gathered.show(&marked);
    gathered.show(&plain);

    assert_eq!(gathered.map, Some(marked));
}

#[test]
fn the_same_answer_is_kept_once_and_an_empty_table_does_not_erase_the_last_one() {
    let mut gathered = Gathered::default();
    let first = ToolOutput {
        answer: "Cukup.".to_owned(),
        production: vec![row("Es Teh")],
        ..ToolOutput::default()
    };
    let second = ToolOutput {
        answer: "Cukup.".to_owned(),
        ..ToolOutput::default()
    };

    gathered.absorb(&first);
    gathered.absorb(&second);

    assert_eq!(gathered.answers, ["Cukup."]);
    assert_eq!(gathered.production, [row("Es Teh")]);
}
