use super::area_names::words;

const DUPLICATE_WORDS: [&str; 4] = ["ganda", "duplikat", "dobel", "double"];
const PLAN_WORDS: [&str; 2] = ["produksi", "prioritas"];
const TOMORROW: &str = "besok";
const MAKE_WORDS: [&str; 6] = ["buat", "bikin", "masak", "dibuat", "dibikin", "dimasak"];
const MUST_MAKE: [&str; 3] = ["harus dibuat", "harus dibikin", "harus dimasak"];
const WHY_WORDS: [&str; 2] = ["kenapa", "mengapa"];
const STOCK_WORDS: [&str; 3] = ["stok", "stock", "persediaan"];
const SALES_WORDS: [&str; 3] = ["penjualan", "terjual", "terlaris"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KitchenIntent {
    Duplicates,
    Plan,
    Reason,
    Stock,
    Sales,
}

#[must_use]
pub fn kitchen_intent(message: &str) -> Option<KitchenIntent> {
    let text = message.to_lowercase();
    let words = words(&text);
    let says = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    let tomorrow = says(&[TOMORROW]) && says(&MAKE_WORDS);
    let must = MUST_MAKE.iter().any(|phrase| text.contains(phrase));
    if says(&DUPLICATE_WORDS) {
        Some(KitchenIntent::Duplicates)
    } else if says(&WHY_WORDS) && says(&MAKE_WORDS) {
        Some(KitchenIntent::Reason)
    } else if says(&PLAN_WORDS) || tomorrow || must {
        Some(KitchenIntent::Plan)
    } else if says(&STOCK_WORDS) {
        Some(KitchenIntent::Stock)
    } else if says(&SALES_WORDS) || (says(&["laku"]) && says(&["menu"])) {
        Some(KitchenIntent::Sales)
    } else {
        None
    }
}
