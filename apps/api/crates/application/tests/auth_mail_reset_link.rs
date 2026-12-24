use pandu_application::auth::mail::{RESET_LINK_SUBJECT, reset_link_message};
use pandu_domain::user::Email;

const LINK: &str = "https://pandu.example/atur-ulang-kata-sandi#token=abc_DEF-123";

fn message_with(link: &str) -> pandu_domain::ports::EmailMessage {
    reset_link_message(&Email::parse("rani@kopisenja.id").unwrap(), link)
}

#[test]
fn the_subject_is_plain_indonesian() {
    let message = message_with(LINK);

    assert_eq!(message.subject, RESET_LINK_SUBJECT);
    assert_eq!(message.subject, "Atur ulang kata sandi PANDU");
    assert_eq!(message.to.as_str(), "rani@kopisenja.id");
}

#[test]
fn the_greeting_is_neutral_so_an_account_name_can_never_carry_a_message() {
    let message = message_with(LINK);

    assert!(message.text.starts_with("Halo,\n"));
    assert!(message.html.contains(">Halo,</p>"));
}

#[test]
fn the_plain_text_carries_link_validity_and_the_ignore_line() {
    let text = message_with(LINK).text;

    assert!(text.contains(LINK));
    assert!(text.contains("30 menit"));
    assert!(text.contains("hanya bisa dipakai sekali"));
    assert!(text.contains("abaikan saja email ini"));
    assert!(text.trim_end().ends_with("Tim PANDU"));
}

#[test]
fn the_html_has_the_button_and_the_same_promises() {
    let html = message_with(LINK).html;

    assert!(html.contains(&format!("href=\"{LINK}\"")));
    assert!(html.contains("Pilih kata sandi baru"));
    assert!(html.contains("30 menit"));
    assert!(html.contains("abaikan saja email ini"));
}

#[test]
fn a_link_with_markup_cannot_break_out_of_the_attribute() {
    let html = message_with("https://x/\"><script>").html;

    assert!(!html.contains("<script>"));
    assert!(html.contains("&quot;&gt;&lt;script&gt;"));
}
