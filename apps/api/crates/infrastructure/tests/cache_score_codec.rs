use pandu_application::area::scoring::score_areas;
use pandu_domain::StorageError;
use pandu_domain::area::ScoredArea;
use pandu_domain::area::{Profile, Verdict};
use pandu_infrastructure::cache::score_codec::{decode, encode};
use pandu_testkit::{area_record, thirty_area_records};
use serde_json::Value;

fn board() -> Vec<ScoredArea> {
    score_areas(Profile::Coffee, thirty_area_records()).expect("valid records")
}

fn encoded_rows() -> Vec<Value> {
    let payload = encode(&board()).expect("encodes");
    serde_json::from_str(&payload).expect("valid json")
}

fn decode_edited(edit: impl FnOnce(&mut Value)) -> Result<Vec<ScoredArea>, StorageError> {
    let mut rows = encoded_rows();
    edit(&mut rows[0]);
    decode(&serde_json::to_string(&rows).expect("serializes"))
}

fn is_corrupt<T>(result: Result<T, StorageError>) -> bool {
    result.is_err_and(|error| matches!(error, StorageError::Corrupt(_)))
}

#[test]
fn a_full_board_survives_the_round_trip() {
    let decoded = decode(&encode(&board()).expect("encodes")).expect("decodes");
    assert_eq!(decoded, board());
}

#[test]
fn an_empty_board_survives_the_round_trip() {
    assert_eq!(decode(&encode(&[]).expect("encodes")), Ok(Vec::new()));
}

#[test]
fn unicode_empty_texts_and_extreme_numbers_survive() {
    let mut record = area_record(
        1,
        "Ciumbuleuit 🌿 \"kutip\"",
        [0, 1, 999_999, 1_000_000, 5, 6],
    );
    record.facts.reasons = vec![String::new(), "baris\nbaru".to_owned()];
    record.facts.risks = Vec::new();
    record.population = u32::MAX;
    record.counts.cafe = u32::MAX;
    record.area_km2_scaled = u64::MAX / 4;
    let board = score_areas(Profile::Eatery, vec![record]).expect("valid record");
    let decoded = decode(&encode(&board).expect("encodes")).expect("decodes");
    assert_eq!(decoded, board);
}

#[test]
fn text_that_is_not_json_is_corrupt() {
    for payload in ["", "bukan json", "{", "[{", "null", "{}", "\"teks\"", "42"] {
        assert!(is_corrupt(decode(payload)), "{payload:?}");
    }
}

#[test]
fn a_truncated_payload_is_corrupt() {
    let payload = encode(&board()).expect("encodes");
    assert!(is_corrupt(decode(&payload[..payload.len() / 2])));
    assert!(is_corrupt(decode(&payload[..payload.len() - 1])));
}

#[test]
fn a_row_with_an_unknown_field_is_corrupt() {
    let result = decode_edited(|row| {
        row["tambahan"] = Value::from(1);
    });
    assert!(is_corrupt(result));
}

#[test]
fn a_row_with_a_missing_or_mistyped_field_is_corrupt() {
    assert!(is_corrupt(decode_edited(|row| {
        row.as_object_mut().expect("object").remove("name");
    })));
    assert!(is_corrupt(decode_edited(|row| {
        row["population"] = Value::from("banyak");
    })));
    assert!(is_corrupt(decode_edited(|row| {
        row["score"] = Value::from(300);
    })));
    assert!(is_corrupt(decode_edited(|row| {
        row["verdict"] = Value::from("sangat_hebat");
    })));
}

#[test]
fn a_rank_outside_one_to_thirty_is_corrupt() {
    for rank in [0, 31, 255] {
        assert!(is_corrupt(decode_edited(
            |row| row["rank"] = Value::from(rank)
        )));
        assert!(is_corrupt(decode_edited(
            |row| row["density_rank"] = Value::from(rank)
        )));
    }
}

#[test]
fn a_factor_outside_zero_to_one_million_is_corrupt() {
    for value in [-1, 1_000_001] {
        assert!(is_corrupt(decode_edited(|row| {
            row["factors"][0] = Value::from(value);
        })));
    }
    assert!(is_corrupt(decode_edited(|row| {
        row["factors"] = Value::from(vec![1, 2, 3]);
    })));
}

#[test]
fn every_verdict_keeps_its_meaning() {
    let records = [10_i64, 55, 70, 90]
        .into_iter()
        .zip(1..)
        .map(|(points, id)| area_record(id, &format!("Area {id}"), [points * 10_000; 6]))
        .collect();
    let board = score_areas(Profile::Coffee, records).expect("valid records");
    let mut verdicts: Vec<Verdict> = board.iter().map(|area| area.verdict).collect();
    verdicts.dedup();
    assert_eq!(verdicts.len(), 4);
    let decoded = decode(&encode(&board).expect("encodes")).expect("decodes");
    assert_eq!(decoded, board);
}
