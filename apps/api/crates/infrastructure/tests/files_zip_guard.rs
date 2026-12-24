#[path = "common/archive.rs"]
mod archive;

use archive::archive;
use pandu_domain::ports::SheetError;
use pandu_infrastructure::files::zip_guard::{MAX_ENTRIES, MAX_UNPACKED_BYTES, check};

#[test]
fn an_ordinary_archive_passes() {
    assert_eq!(check(&archive(&[("a.xml", b"<a/>")])), Ok(()));
}

#[test]
fn a_small_file_that_unpacks_huge_is_refused() {
    let zeros = vec![0u8; usize::try_from(MAX_UNPACKED_BYTES).unwrap() + 1];
    let bomb = archive(&[("a.xml", &zeros)]);

    assert!(bomb.len() < 100_000);
    assert_eq!(check(&bomb), Err(SheetError::TooLarge));
}

#[test]
fn the_unpacked_budget_is_shared_by_all_entries() {
    let half = vec![0u8; usize::try_from(MAX_UNPACKED_BYTES / 2).unwrap() + 1];

    let found = check(&archive(&[("a.xml", &half), ("b.xml", &half)]));

    assert_eq!(found, Err(SheetError::TooLarge));
}

#[test]
fn too_many_entries_and_broken_archives_are_refused() {
    let names: Vec<String> = (0..=MAX_ENTRIES)
        .map(|number| format!("{number}"))
        .collect();
    let files: Vec<(&str, &[u8])> = names
        .iter()
        .map(|name| (name.as_str(), b"x".as_slice()))
        .collect();

    assert_eq!(check(&archive(&files)), Err(SheetError::TooLarge));
    assert_eq!(check(b"PK\x03\x04rusak"), Err(SheetError::Unreadable));
}
