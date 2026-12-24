use chrono::NaiveDate;
use pandu_domain::sales::{NumberError, parse_date, parse_whole};

#[test]
fn both_the_machine_and_the_indonesian_date_order_are_read() {
    let expected = NaiveDate::from_ymd_opt(2026, 12, 6);

    for raw in [
        "2026-12-06",
        "2026/12/6",
        "06/12/2026",
        "6-12-2026",
        " 2026-12-06 ",
        "2026-12-06T10:00:00Z",
        "06/12/2026 10:00",
    ] {
        assert_eq!(parse_date(raw), expected, "{raw}");
    }
}

#[test]
fn impossible_or_ambiguous_dates_are_refused() {
    for raw in [
        "",
        "   ",
        "kemarin",
        "31/02/2026",
        "2026-13-01",
        "06/12/26",
        "2026-12",
        "2026-12-06-01",
        "06122026",
        "+2026-12-06",
        "12345-12-06",
    ] {
        assert_eq!(parse_date(raw), None, "{raw}");
    }
}

#[test]
fn indonesian_and_english_thousands_and_rupiah_prefixes_are_read() {
    for (raw, expected) in [
        ("0", 0),
        ("24000", 24_000),
        ("24.000", 24_000),
        ("24,000", 24_000),
        ("1.234.567", 1_234_567),
        ("Rp 24.000", 24_000),
        ("rp.24000", 24_000),
        ("24.000,00", 24_000),
        ("24,000.00", 24_000),
        (" 12 ", 12),
    ] {
        assert_eq!(parse_whole(raw), Ok(expected), "{raw}");
    }
}

#[test]
fn fractions_broken_groups_and_words_are_not_whole_numbers() {
    for raw in [
        "",
        "Rp",
        "dua",
        "12,5",
        "12.5",
        "1.00.000",
        "0.500",
        "1.000.00.0",
        "1e5",
        "1234567890123456",
        "Rupiah 5",
        "é5",
    ] {
        assert_eq!(parse_whole(raw), Err(NumberError::NotWhole), "{raw}");
    }
}

#[test]
fn negative_amounts_are_named_as_negative() {
    for raw in ["-1", " -24.000", "Rp -5"] {
        assert_eq!(parse_whole(raw), Err(NumberError::Negative), "{raw}");
    }
}
