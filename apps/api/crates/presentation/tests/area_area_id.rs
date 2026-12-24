use pandu_presentation::area::area_id::parse_area_id;

fn code_of(raw: &str) -> String {
    parse_area_id(raw, "path.id").expect_err(raw).code
}

#[test]
fn whole_numbers_inside_the_range_are_accepted() {
    for (raw, id) in [
        ("0", 0),
        ("4", 4),
        ("29", 29),
        ("32767", 32767),
        ("007", 7),
        (" 5 ", 5),
        ("+8", 8),
        ("-0", 0),
    ] {
        assert_eq!(parse_area_id(raw, "path.id"), Ok(id), "{raw}");
    }
}

#[test]
fn numbers_outside_the_range_are_out_of_range_not_invalid() {
    for raw in [
        "-1",
        "-32768",
        "32768",
        "65535",
        "65536",
        "2147483648",
        "99999999999999999999999999999999999999999999",
        "-99999999999999999999999999999999999999999999",
    ] {
        assert_eq!(code_of(raw), "ID_OUT_OF_RANGE", "{raw}");
    }
}

#[test]
fn anything_that_is_not_a_whole_number_is_invalid() {
    for raw in [
        "", " ", "abc", "1.0", "1e3", "0x1", "١٢", "1 2", "--1", "+-1", "٣", "1_000", "∞", "NaN",
        "\u{0}", "4\n5",
    ] {
        assert_eq!(code_of(raw), "INVALID_ID", "{raw:?}");
    }
}

#[test]
fn the_issue_points_at_the_given_location() {
    let issue = parse_area_id("x", "query.ids").unwrap_err();

    assert_eq!(issue.location, "query.ids");
    assert_eq!(
        issue.detail,
        "Nomor area harus berupa angka bulat, misalnya 4."
    );
}

#[test]
fn the_range_message_names_the_largest_valid_number() {
    let issue = parse_area_id("-1", "path.id").unwrap_err();

    assert_eq!(issue.detail, "Nomor area harus antara 0 dan 32767.");
}

#[test]
fn a_huge_input_is_rejected_quickly_without_panicking() {
    let long = "9".repeat(1_000_000);

    assert_eq!(code_of(&long), "ID_OUT_OF_RANGE");
}
