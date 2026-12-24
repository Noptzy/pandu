use chrono::NaiveDate;
use pandu_domain::approval::{ActionSummary, Detail};
use pandu_domain::menu::MenuItem;
use pandu_domain::production::PlanLine;

use super::card_text::{day_label, name_list};

const SKIPPED_NAMES: usize = 10;

#[must_use]
pub fn production_plan_card(
    plan_date: NaiveDate,
    menu: &[MenuItem],
    lines: &[PlanLine],
) -> ActionSummary {
    let day = day_label(plan_date);
    let total: u64 = lines.iter().map(|line| u64::from(line.quantity)).sum();
    let mut details = vec![Detail::new("Menu dibuat", format!("{} menu", lines.len()))];
    details.extend(lines.iter().map(|line| {
        Detail::new(
            &line.name,
            format!("{} {}", line.quantity, line.unit.as_str()),
        )
    }));
    details.push(Detail::new("Total", format!("{total} porsi")));
    let skipped: Vec<&str> = menu
        .iter()
        .filter(|item| lines.iter().all(|line| line.menu_item_id != item.id))
        .map(|item| item.fields.name.as_str())
        .collect();
    if !skipped.is_empty() {
        details.push(Detail::new(
            "Tidak dibuat",
            name_list(&skipped, SKIPPED_NAMES),
        ));
    }
    ActionSummary {
        title: format!("Pakai rencana produksi {day}"),
        description: format!("{} menu, {total} porsi, untuk {day}.", lines.len()),
        details,
    }
}
