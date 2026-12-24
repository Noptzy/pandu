use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use pandu_domain::menu::MenuItem;
use pandu_domain::ports::SheetRow;
use pandu_domain::sales::SaleFacts;
use uuid::Uuid;

use super::preview::{PreviewRow, RowStatus};
use super::row::{cell, date_of, quantity_of, revenue_of, text_of};
use super::table::Columns;

const SHOWN_NAME_CHARS: usize = 40;

#[derive(Debug, Clone)]
struct ParsedRow {
    preview: PreviewRow,
    facts: Option<SaleFacts>,
}

fn menu_index(menu: &[MenuItem]) -> HashMap<String, Uuid> {
    menu.iter()
        .map(|item| (item.fields.name.to_lowercase(), item.id))
        .collect()
}

fn product_of(name: &str, menu: &HashMap<String, Uuid>) -> Result<Uuid, String> {
    if name.is_empty() {
        return Err("Nama produk belum diisi".to_owned());
    }
    menu.get(&name.to_lowercase()).copied().ok_or_else(|| {
        format!(
            "\"{}\" belum ada di daftar menu",
            name.chars().take(SHOWN_NAME_CHARS).collect::<String>()
        )
    })
}

fn parse(
    row: &SheetRow,
    columns: Columns,
    menu: &HashMap<String, Uuid>,
    today: NaiveDate,
) -> ParsedRow {
    let product_name = text_of(cell(row, columns.product));
    let date = date_of(cell(row, columns.date), today);
    let product = product_of(&product_name, menu);
    let quantity = quantity_of(cell(row, columns.quantity));
    let revenue = revenue_of(cell(row, columns.revenue));
    let mut preview = PreviewRow {
        line: row.line,
        date: date.as_ref().ok().copied(),
        product_name,
        quantity: quantity.as_ref().ok().copied(),
        revenue: revenue.as_ref().ok().copied(),
        status: RowStatus::Valid,
        reason: None,
    };
    let facts = date.and_then(|date| {
        Ok(SaleFacts {
            date,
            menu_item_id: product?,
            quantity: quantity?,
            revenue: revenue?,
        })
    });
    match facts {
        Ok(facts) => ParsedRow {
            preview,
            facts: Some(facts),
        },
        Err(reason) => {
            preview.status = RowStatus::Invalid;
            preview.reason = Some(reason);
            ParsedRow {
                preview,
                facts: None,
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Parsed {
    rows: Vec<ParsedRow>,
}

impl Parsed {
    #[must_use]
    pub fn new(data: &[SheetRow], columns: Columns, menu: &[MenuItem], today: NaiveDate) -> Self {
        let menu = menu_index(menu);
        Self {
            rows: data
                .iter()
                .map(|row| parse(row, columns, &menu, today))
                .collect(),
        }
    }

    #[must_use]
    pub fn date_span(&self) -> Option<(NaiveDate, NaiveDate)> {
        let dates = self.rows.iter().filter_map(|row| row.facts.map(|f| f.date));
        dates.clone().min().zip(dates.max())
    }
}

#[must_use]
pub fn classify(parsed: Parsed, stored: &[SaleFacts]) -> (Vec<PreviewRow>, Vec<SaleFacts>) {
    let stored: HashSet<SaleFacts> = stored.iter().copied().collect();
    let mut first_lines: HashMap<SaleFacts, u32> = HashMap::new();
    let mut valid = Vec::new();
    let rows = parsed
        .rows
        .into_iter()
        .map(|ParsedRow { mut preview, facts }| {
            let Some(facts) = facts else {
                return preview;
            };
            let reason = if stored.contains(&facts) {
                Some("Sama persis dengan penjualan yang sudah tersimpan".to_owned())
            } else {
                first_lines
                    .get(&facts)
                    .map(|line| format!("Sama persis dengan baris {line} di file ini"))
            };
            if reason.is_some() {
                preview.status = RowStatus::Duplicate;
                preview.reason = reason;
            } else {
                first_lines.insert(facts, preview.line);
                valid.push(facts);
            }
            preview
        })
        .collect();
    (rows, valid)
}
