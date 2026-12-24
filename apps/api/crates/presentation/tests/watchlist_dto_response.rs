use chrono::{TimeZone, Utc};
use pandu_application::watchlist::WatchlistView;
use pandu_domain::area::{Profile, Rank, Verdict};
use pandu_domain::watchlist::SavedBy;
use pandu_presentation::watchlist::dto::WatchlistResponse;
use serde_json::{Value, json};
use uuid::Uuid;

#[test]
fn an_item_is_written_in_camel_case_with_a_null_note() {
    let view = WatchlistView {
        id: Uuid::from_u128(1),
        area_id: 15,
        area_name: "Kiaracondong".to_owned(),
        profile: Profile::Eatery,
        score: 70,
        rank: Rank::new(2).unwrap(),
        verdict: Verdict::Promising,
        note: None,
        saved_by: SavedBy::Assistant,
        saved_by_name: "Rani Lestari".to_owned(),
        created_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap(),
    };

    let body = serde_json::to_value(WatchlistResponse::from(&view)).unwrap();

    assert_eq!(body["areaId"], 15);
    assert_eq!(body["areaName"], "Kiaracondong");
    assert_eq!(body["profile"], "makan");
    assert_eq!(body["rank"], 2);
    assert_eq!(body["verdict"], "promising");
    assert_eq!(body["note"], Value::Null);
    assert_eq!(body["savedBy"], "assistant");
    assert_eq!(body["createdAt"], json!("2026-12-18T09:00:00Z"));
    assert_eq!(body.as_object().unwrap().len(), 11);
}
