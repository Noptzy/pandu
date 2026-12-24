use serde_json::{Value, json};

pub fn profile_facts() -> Value {
    json!({
        "factors": { "D": 100, "F": 37.931, "P": 0, "K": 12.5, "A": 99.9999, "G": 0.0001 },
        "score": 44,
        "rank": 1,
        "label": "Potensial",
        "confidence": "Tinggi",
        "competitors": 80,
        "competitors_certain": 58,
        "potential_customers": 64860,
        "reasons": ["alasan satu", "alasan dua"],
        "risks": ["risiko satu"]
    })
}
