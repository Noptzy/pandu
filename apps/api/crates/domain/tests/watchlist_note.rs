use pandu_domain::watchlist::{NoteError, WATCHLIST_NOTE_MAX_LENGTH, WatchlistNote};

#[test]
fn a_blank_note_is_no_note() {
    for raw in ["", "   ", "\t\n "] {
        assert_eq!(WatchlistNote::parse(raw), Ok(None), "{raw:?}");
    }
}

#[test]
fn surrounding_space_is_trimmed() {
    let note = WatchlistNote::parse("  Dekat kampus  ").unwrap().unwrap();

    assert_eq!(note.as_str(), "Dekat kampus");
}

#[test]
fn the_limit_counts_characters_not_bytes() {
    let at_limit = "é".repeat(WATCHLIST_NOTE_MAX_LENGTH);
    let past_limit = "é".repeat(WATCHLIST_NOTE_MAX_LENGTH + 1);

    assert!(WatchlistNote::parse(&at_limit).unwrap().is_some());
    assert_eq!(WatchlistNote::parse(&past_limit), Err(NoteError::TooLong));
}

#[test]
fn emoji_are_kept_as_written() {
    let note = WatchlistNote::parse("Ramai malam ☕🌙").unwrap().unwrap();

    assert_eq!(note.as_str(), "Ramai malam ☕🌙");
}

#[test]
fn control_characters_inside_the_note_are_refused() {
    for raw in ["baris\nbaru", "nol\u{0}", "tab\tdi tengah"] {
        assert_eq!(
            WatchlistNote::parse(raw),
            Err(NoteError::ControlCharacter),
            "{raw:?}"
        );
    }
}
