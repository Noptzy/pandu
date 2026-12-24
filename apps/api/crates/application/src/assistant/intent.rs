use pandu_domain::area::{Profile, ScoredArea};
use pandu_domain::conversation::PastTurn;

use super::area_names::{mentioned, words};
use super::kitchen_intent::{KitchenIntent, kitchen_intent};

const COMPARED: usize = 3;
const SAVE_WORDS: [&str; 6] = ["impan", "impen", "incaran", "catat", "masukkan", "masukin"];
const COFFEE_WORDS: [&str; 5] = ["kopi", "kafe", "cafe", "coffee", "ngopi"];
const EATERY_WORDS: [&str; 5] = ["warung", "makan", "resto", "restoran", "warteg"];
const FEW_RIVALS: [&str; 4] = ["pesaing", "saingan", "sepi", "sedikit"];
const WHY: [&str; 4] = ["kenapa", "alasan", "tertinggi", "terbaik"];
const ANALYSIS: [&str; 8] = [
    "banding", "kenapa", "alasan", "terbaik", "paling", "pesaing", "skor", "jelaskan",
];
const MAP_WORD: &str = "peta";
const EVERY_ONE: [&str; 3] = ["semua", "ketiga", "keduanya"];
const DEFAULT_COMPARED: [&str; COMPARED] = ["Coblong", "Lengkong", "Sukajadi"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    Compare(Vec<String>),
    Overview,
    Fewest,
    Explain(Option<String>),
    Save(Vec<String>),
    Kitchen(KitchenIntent),
    Unknown,
}

fn has(text: &str, fragments: &[&str]) -> bool {
    fragments.iter().any(|fragment| text.contains(fragment))
}

#[must_use]
pub fn asks_to_save(message: &str) -> bool {
    has(&message.to_lowercase(), &SAVE_WORDS)
}

#[must_use]
pub fn stated_profile(message: &str) -> Option<Profile> {
    let words = words(message);
    let says = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    if says(&COFFEE_WORDS) {
        Some(Profile::Coffee)
    } else if says(&EATERY_WORDS) {
        Some(Profile::Eatery)
    } else {
        None
    }
}

fn names(text: &str, board: &[ScoredArea]) -> Vec<String> {
    mentioned(text, board)
        .into_iter()
        .take(COMPARED)
        .map(|area| area.name.clone())
        .collect()
}

fn earlier_names(history: &[PastTurn], board: &[ScoredArea]) -> Vec<String> {
    history
        .iter()
        .rev()
        .flat_map(|turn| [turn.question.as_str(), turn.answer.as_str()])
        .map(|text| names(text, board))
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

fn follow_up(text: &str, earlier: Vec<String>) -> Intent {
    if earlier.len() > 1 && !has(text, &EVERY_ONE) {
        Intent::Compare(earlier)
    } else {
        Intent::Save(earlier)
    }
}

#[must_use]
pub fn read_intent(message: &str, history: &[PastTurn], board: &[ScoredArea]) -> Intent {
    let text = message.to_lowercase();
    let found = names(&text, board);
    let save = asks_to_save(&text);
    if let Some(wanted) = kitchen_intent(&text).filter(|_| found.is_empty()) {
        return Intent::Kitchen(wanted);
    }
    if save && !found.is_empty() && !has(&text, &ANALYSIS) {
        return Intent::Save(found);
    }
    if found.len() > 1 {
        return Intent::Compare(found);
    }
    if let Some(name) = found.into_iter().next() {
        return Intent::Explain(Some(name));
    }
    if has(&text, &FEW_RIVALS) {
        return Intent::Fewest;
    }
    if words(&text).iter().any(|word| word == MAP_WORD) {
        return Intent::Overview;
    }
    if save {
        let earlier = earlier_names(history, board);
        if !earlier.is_empty() {
            return follow_up(&text, earlier);
        }
    }
    if has(&text, &WHY) {
        return Intent::Explain(None);
    }
    if text.contains("banding") {
        return Intent::Compare(DEFAULT_COMPARED.map(str::to_owned).to_vec());
    }
    Intent::Unknown
}
