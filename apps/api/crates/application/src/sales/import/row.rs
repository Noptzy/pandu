use chrono::NaiveDate;
use pandu_domain::ports::{SheetCell, SheetRow};
use pandu_domain::sales::sale::{check_date, check_quantity, check_revenue};
use pandu_domain::sales::{NumberError, SaleFieldError, parse_date, parse_whole};

const SHOWN_CHARS: usize = 40;

#[must_use]
pub fn cell(row: &SheetRow, index: usize) -> &SheetCell {
    row.cells.get(index).unwrap_or(&SheetCell::Empty)
}

#[must_use]
pub fn text_of(value: &SheetCell) -> String {
    match value {
        SheetCell::Empty => String::new(),
        SheetCell::Text(text) => text.trim().to_owned(),
        SheetCell::Number(number) => number.to_string(),
        SheetCell::Date(date) => date.to_string(),
    }
}

fn shown(value: &SheetCell) -> String {
    text_of(value).chars().take(SHOWN_CHARS).collect()
}

pub fn date_of(value: &SheetCell, today: NaiveDate) -> Result<NaiveDate, String> {
    let shown = shown(value);
    if shown.is_empty() {
        return Err("Tanggal belum diisi".to_owned());
    }
    let found = match value {
        SheetCell::Date(date) => Some(*date),
        SheetCell::Text(text) => parse_date(text),
        _ => None,
    };
    let Some(date) = found else {
        return Err(format!(
            "Tanggal \"{shown}\" tidak dikenal. Tulis seperti 2026-12-16 atau 16/12/2026"
        ));
    };
    check_date(date, today).map_err(|error| match error {
        SaleFieldError::DateInFuture => "Tanggal masih di masa depan".to_owned(),
        _ => "Tanggal terlalu lama, periksa tahunnya".to_owned(),
    })
}

fn whole_of(value: &SheetCell, label: &str) -> Result<i64, String> {
    let shown = shown(value);
    if shown.is_empty() {
        return Err(format!("{label} belum diisi"));
    }
    let found = match value {
        SheetCell::Text(text) => parse_whole(text),
        SheetCell::Number(number) if *number < 0.0 => Err(NumberError::Negative),
        SheetCell::Number(number) if number.fract() == 0.0 => parse_whole(&number.to_string()),
        _ => Err(NumberError::NotWhole),
    };
    found.map_err(|error| match error {
        NumberError::Negative => format!("{label} tidak boleh negatif"),
        NumberError::NotWhole => format!("{label} \"{shown}\" harus angka bulat"),
    })
}

pub fn quantity_of(value: &SheetCell) -> Result<u32, String> {
    check_quantity(whole_of(value, "Jumlah")?)
        .map_err(|_| "Jumlah harus 1 sampai 1.000.000".to_owned())
}

pub fn revenue_of(value: &SheetCell) -> Result<i64, String> {
    check_revenue(whole_of(value, "Pendapatan")?).map_err(|_| "Pendapatan terlalu besar".to_owned())
}
