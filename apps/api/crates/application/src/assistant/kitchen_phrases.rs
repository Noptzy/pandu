use pandu_domain::production::{PriorityLine, ProductionNote};

use crate::approval::card_text::{day_label, decimal, name_list, rupiah};
use crate::production::PriorityReport;
use crate::sales::SalesDigest;

pub const PRODUCTION_ACCOUNT_NEEDED: &str = "Kamu perlu akun dulu untuk melihat stok, penjualan, dan rencana produksi usahamu. Masuk atau daftar gratis, lalu minta lagi.";
pub const NO_MENU: &str =
    "Belum ada menu. Tambahkan menu dulu di halaman Produksi, lalu catat penjualannya.";
const NO_SALES: &str = "Belum ada penjualan 30 hari terakhir, jadi jumlah produksi belum bisa dihitung. Catat penjualan dulu di halaman Produksi.";
const NO_DIGEST: &str = "Belum ada penjualan yang tercatat dalam 30 hari terakhir.";
const SHOWN: usize = 5;
const BEST: usize = 3;

fn leftover_note(line: &PriorityLine) -> String {
    format!(
        " Stok {} masih {}, habiskan dulu sebelum lewat masa simpan.",
        line.name, line.stock
    )
}

#[must_use]
pub fn priority_answer(report: &PriorityReport) -> String {
    if report.items.is_empty() {
        return NO_MENU.to_owned();
    }
    if report.sales_rows == 0 {
        return NO_SALES.to_owned();
    }
    let day = day_label(report.plan_date);
    let (made, skipped): (Vec<&PriorityLine>, Vec<&PriorityLine>) =
        report.items.iter().partition(|line| line.quantity > 0);
    if made.is_empty() {
        return format!(
            "Stok semua menu masih cukup, jadi tidak ada yang perlu dibuat untuk {day}."
        );
    }
    let first = format!(
        "Untuk {day}, buat **{} menu, {} porsi**.",
        made.len(),
        report.total_quantity()
    );
    if skipped.is_empty() {
        return first;
    }
    let names: Vec<&str> = skipped.iter().map(|line| line.name.as_str()).collect();
    let leftover = skipped
        .iter()
        .filter(|line| overstocked(line))
        .map(|line| leftover_note(line))
        .collect::<Vec<String>>()
        .concat();
    format!(
        "{first}\n\n{} tidak perlu dibuat.{leftover}",
        name_list(&names, SHOWN)
    )
}

#[must_use]
pub fn amount(line: &PriorityLine) -> String {
    format!("{} {}", line.quantity, line.unit.as_str())
}

#[must_use]
pub fn menu_answer(line: &PriorityLine) -> String {
    let Some(note) = line.note else {
        return format!(
            "Stok {} tinggal {} dan biasanya laku {} per hari.\n\nBesok perlu dibuat **{}**.",
            line.name,
            line.stock,
            decimal(line.daily_sales, 0),
            amount(line)
        );
    };
    let stock = format!(
        "Stok {} masih **{} {}** dan biasanya laku {} per hari",
        line.name,
        line.stock,
        line.unit.as_str(),
        decimal(line.daily_sales, 0)
    );
    match note {
        ProductionNote::NoSalesYet => format!(
            "Belum ada penjualan {} dalam 30 hari terakhir, jadi jumlahnya belum bisa dihitung.",
            line.name
        ),
        ProductionNote::StockStillEnough => {
            format!("{stock}.\n\nItu masih cukup untuk besok, jadi belum perlu dibuat lagi.")
        }
        ProductionNote::StockOutlastsShelfLife {
            cover_tenths,
            shelf_life_days,
            ..
        } => format!(
            "{stock}, jadi cukup untuk {},{} hari.\n\nMasa simpannya hanya {shelf_life_days} hari. Kalau ditambah lagi besok, sebagian kemungkinan basi sebelum terjual.",
            cover_tenths / 10,
            cover_tenths % 10
        ),
    }
}

fn named(report: &PriorityReport, wanted: fn(&PriorityLine) -> bool) -> Vec<&str> {
    report
        .items
        .iter()
        .filter(|line| wanted(line))
        .map(|line| line.name.as_str())
        .collect()
}

#[must_use]
pub fn overstocked(line: &PriorityLine) -> bool {
    matches!(
        line.note,
        Some(ProductionNote::StockOutlastsShelfLife { .. })
    )
}

#[must_use]
pub fn stock_answer(report: &PriorityReport) -> String {
    if report.items.is_empty() {
        return NO_MENU.to_owned();
    }
    let groups: [(&str, Vec<&str>); 4] = [
        ("Perlu dibuat lagi", named(report, |line| line.quantity > 0)),
        (
            "Masih cukup",
            named(report, |line| {
                line.note == Some(ProductionNote::StockStillEnough)
            }),
        ),
        (
            "Terlalu banyak untuk masa simpannya",
            named(report, overstocked),
        ),
        (
            "Belum ada penjualan",
            named(report, |line| line.note == Some(ProductionNote::NoSalesYet)),
        ),
    ];
    groups
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(label, names)| format!("{label}: {}.", name_list(&names, SHOWN)))
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub fn sales_answer(digest: &SalesDigest) -> String {
    let duplicates = match digest.duplicates {
        0 => String::new(),
        found => format!(" Ada {found} baris penjualan yang tercatat ganda."),
    };
    if digest.rows == 0 {
        return format!("{NO_DIGEST}{duplicates}");
    }
    let best: Vec<String> = digest
        .best
        .iter()
        .take(BEST)
        .map(|sold| format!("{} ({})", sold.name, sold.units))
        .collect();
    format!(
        "Dalam 30 hari terakhir terjual {} porsi dengan pendapatan {}. Paling laku: {}.{duplicates}",
        digest.units,
        rupiah(digest.revenue),
        best.join(", ")
    )
}
