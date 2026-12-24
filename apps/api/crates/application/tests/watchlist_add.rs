use pandu_application::watchlist::{AddWatchlistCommand, InvalidItem, WatchlistError};
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::watchlist::{SavedBy, WATCHLIST_NOTE_MAX_LENGTH};
use pandu_testkit::decision_world::{add_command, add_watchlist, decision_ports, owner};
use pandu_testkit::thirty_area_records;

#[tokio::test]
async fn an_area_is_saved_by_the_owner_with_its_current_score() {
    let ports = decision_ports();
    let mine = owner(1);
    let command = AddWatchlistCommand {
        note: Some("  Dekat kampus  ".to_owned()),
        ..add_command(3, "makan")
    };

    let view = add_watchlist(&ports).execute(&mine, command).await.unwrap();

    assert_eq!(view.area_name, thirty_area_records()[2].name);
    assert_eq!(view.profile, Profile::Eatery);
    assert_eq!(view.note.as_deref(), Some("Dekat kampus"));
    assert_eq!(view.saved_by, SavedBy::Owner);
    assert!(view.score <= 100);
    assert_eq!(ports.watchlist.items()[0].business_id, mine.business_id);
}

#[tokio::test]
async fn the_same_area_and_profile_is_saved_once_per_business() {
    let ports = decision_ports();
    let use_case = add_watchlist(&ports);
    use_case
        .execute(&owner(1), add_command(3, "kopi"))
        .await
        .unwrap();

    let again = use_case.execute(&owner(1), add_command(3, "kopi")).await;

    assert_eq!(again.unwrap_err(), WatchlistError::AlreadySaved);
    assert!(
        use_case
            .execute(&owner(1), add_command(3, "makan"))
            .await
            .is_ok()
    );
    assert!(
        use_case
            .execute(&owner(2), add_command(3, "kopi"))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn every_bad_field_is_reported_at_once() {
    let ports = decision_ports();
    let command = AddWatchlistCommand {
        area_id: None,
        profile: "coffee".to_owned(),
        note: Some("x".repeat(WATCHLIST_NOTE_MAX_LENGTH + 1)),
    };

    let outcome = add_watchlist(&ports).execute(&owner(1), command).await;

    assert_eq!(
        outcome.unwrap_err(),
        WatchlistError::InvalidInput(vec![
            InvalidItem::UnknownArea,
            InvalidItem::UnknownProfile,
            InvalidItem::NoteTooLong,
        ])
    );
    assert_eq!(ports.watchlist.items().len(), 0);
}

#[tokio::test]
async fn areas_that_do_not_exist_are_refused() {
    let ports = decision_ports();
    for area in [-1, 0, 31, 70_000, i32::MAX] {
        let outcome = add_watchlist(&ports)
            .execute(&owner(1), add_command(area, "kopi"))
            .await;

        assert_eq!(
            outcome.unwrap_err(),
            WatchlistError::InvalidInput(vec![InvalidItem::UnknownArea]),
            "{area}"
        );
    }
}

#[tokio::test]
async fn a_control_character_in_the_note_is_refused() {
    let ports = decision_ports();
    let command = AddWatchlistCommand {
        note: Some("a\nb".to_owned()),
        ..add_command(3, "kopi")
    };

    let outcome = add_watchlist(&ports).execute(&owner(1), command).await;

    assert_eq!(
        outcome.unwrap_err(),
        WatchlistError::InvalidInput(vec![InvalidItem::NoteControlCharacter])
    );
}

#[tokio::test]
async fn a_failing_store_saves_nothing() {
    let ports = decision_ports();
    ports.watchlist.fail_next_with(StorageError::Unavailable);

    let outcome = add_watchlist(&ports)
        .execute(&owner(1), add_command(3, "kopi"))
        .await;

    assert_eq!(
        outcome.unwrap_err(),
        WatchlistError::Infrastructure(StorageError::Unavailable)
    );
    assert_eq!(ports.watchlist.items().len(), 0);
}
