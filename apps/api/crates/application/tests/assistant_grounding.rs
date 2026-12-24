use pandu_application::assistant::grounding::is_grounded;
use pandu_application::assistant::model::{ModelMessage, ModelRequest, ToolResult};
use serde_json::json;

fn request() -> ModelRequest {
    ModelRequest {
        instruction: "Ada 30 kecamatan.".to_owned(),
        messages: vec![
            ModelMessage::User("Modal saya Rp1.500.000, mulai 2027".to_owned()),
            ModelMessage::Results(vec![ToolResult {
                id: None,
                name: "score_areas".to_owned(),
                response: json!({ "score": 72, "weight": 0.25, "rent": 2_500_000, "ratio": 41.67, "date": "2026-12-24" }),
            }]),
        ],
        tools: Vec::new(),
    }
}

#[test]
fn numbers_taken_from_the_data_pass() {
    for answer in [
        "Skornya 72 dari 100 di antara 30 kecamatan.",
        "Bobot sewa 25% dengan sewa Rp2.500.000.",
        "Rasionya 41,7 atau dibulatkan 42.",
        "Data per 24 Desember 2026, modal Rp1.500.000.",
        "1. Coblong\n2. Lengkong: pilih 3 teratas.",
        "Belum ada angka yang bisa kusebut.",
    ] {
        assert!(is_grounded(answer, &request()), "{answer}");
    }
}

#[test]
fn numbers_the_data_does_not_hold_are_caught() {
    for answer in [
        "Skornya 88.",
        "Sewanya Rp9.750.000 per bulan.",
        "Omzet naik 63%.",
        "Rasionya 41,2.",
        "Produksi 57 porsi besok.",
    ] {
        assert!(!is_grounded(answer, &request()), "{answer}");
    }
}

#[test]
fn numbers_from_the_model_s_own_tool_arguments_do_not_count() {
    let mut asked = request();
    asked.messages.push(ModelMessage::Calls(
        json!({ "args": { "budget": 987_654 } }),
    ));

    assert!(!is_grounded("Anggaran 987654.", &asked));
}
