use pandu_infrastructure::email::smtp_data::data_payload;

#[test]
fn every_line_ends_with_crlf_and_the_payload_ends_with_the_terminator() {
    assert_eq!(data_payload("satu\r\ndua\r\n"), "satu\r\ndua\r\n.\r\n");
}

#[test]
fn bare_line_feeds_become_crlf_and_a_missing_final_newline_is_added() {
    assert_eq!(data_payload("satu\ndua"), "satu\r\ndua\r\n.\r\n");
}

#[test]
fn a_line_that_starts_with_a_dot_gets_a_second_dot() {
    assert_eq!(
        data_payload(".rahasia\r\nbiasa\r\n.\r\n..dua"),
        "..rahasia\r\nbiasa\r\n..\r\n...dua\r\n.\r\n"
    );
}

#[test]
fn a_dot_inside_a_line_is_left_alone() {
    assert_eq!(data_payload("a.b\r\nc ."), "a.b\r\nc .\r\n.\r\n");
}

#[test]
fn an_empty_message_is_just_the_terminator() {
    assert_eq!(data_payload(""), ".\r\n");
}

#[test]
fn empty_lines_are_kept() {
    assert_eq!(data_payload("a\r\n\r\n\r\nb"), "a\r\n\r\n\r\nb\r\n.\r\n");
}

#[test]
fn a_message_can_never_end_the_data_early() {
    let hostile = "isi\r\n.\r\nMAIL FROM:<jahat@x.id>\r\n.\r\n";

    let payload = data_payload(hostile);

    let bare_dots = payload.split("\r\n").filter(|line| *line == ".").count();
    assert_eq!(bare_dots, 1);
    assert!(payload.ends_with("\r\n.\r\n"));
}
