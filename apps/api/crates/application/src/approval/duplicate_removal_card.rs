use pandu_domain::approval::{ActionSummary, Detail};
use pandu_domain::sales::{SaleFacts, SaleRecord};

use super::card_text::{date_label, rupiah};

const SHOWN_GROUPS: usize = 10;

fn groups(copies: &[SaleRecord]) -> Vec<(SaleFacts, &str, usize)> {
    let mut found: Vec<(SaleFacts, &str, usize)> = Vec::new();
    for copy in copies {
        match found.iter_mut().find(|group| group.0 == copy.sale.facts) {
            Some(group) => group.2 += 1,
            None => found.push((copy.sale.facts, &copy.product_name, 1)),
        }
    }
    found
}

#[must_use]
pub fn duplicate_removal_card(requested: usize, copies: &[SaleRecord]) -> ActionSummary {
    let groups = groups(copies);
    let mut details: Vec<Detail> = groups
        .iter()
        .take(SHOWN_GROUPS)
        .map(|(facts, name, rows)| {
            Detail::new(
                &format!("{name}, {}", date_label(facts.date)),
                format!(
                    "{rows} baris dihapus (terjual {}, {})",
                    facts.quantity,
                    rupiah(facts.revenue)
                ),
            )
        })
        .collect();
    let hidden: usize = groups.iter().skip(SHOWN_GROUPS).map(|group| group.2).sum();
    if hidden > 0 {
        details.push(Detail::new(
            "Penjualan lainnya",
            format!("{hidden} baris dihapus"),
        ));
    }
    details.push(Detail::new("Total dihapus", format!("{requested} baris")));
    ActionSummary {
        title: format!("Hapus {requested} baris penjualan ganda"),
        description: "Baris yang tercatat lebih dari sekali dihapus. Satu baris dari tiap penjualan tetap disimpan."
            .to_owned(),
        details,
    }
}
