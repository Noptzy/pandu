use chrono::{TimeZone, Utc};
use pandu_domain::ports::EmailMessage;
use pandu_domain::user::Email;
use pandu_infrastructure::email::mime_message::build;
use uuid::Uuid;

const UNIQUE: Uuid = Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);

fn message(subject: &str, text: &str, html: &str) -> EmailMessage {
    EmailMessage {
        to: Email::parse("rani@kopisenja.id").unwrap(),
        subject: subject.to_owned(),
        text: text.to_owned(),
        html: html.to_owned(),
    }
}

fn built(message: &EmailMessage) -> String {
    let sent_at = Utc
        .with_ymd_and_hms(2026, 12, 18, 9, 30, 0)
        .single()
        .unwrap();
    build("noreply@pandu.id", message, sent_at, UNIQUE)
}

#[test]
fn the_headers_name_sender_recipient_subject_date_and_id() {
    let mime = built(&message(
        "Atur ulang kata sandi PANDU",
        "teks",
        "<p>html</p>",
    ));

    assert!(mime.starts_with("Date: Fri, 18 Dec 2026 09:30:00 +0000\r\n"));
    assert!(mime.contains("\r\nFrom: PANDU <noreply@pandu.id>\r\n"));
    assert!(mime.contains("\r\nTo: <rani@kopisenja.id>\r\n"));
    assert!(mime.contains("\r\nSubject: Atur ulang kata sandi PANDU\r\n"));
    assert!(mime.contains("\r\nMessage-ID: <0123456789abcdef0123456789abcdef@pandu.id>\r\n"));
    assert!(mime.contains("\r\nMIME-Version: 1.0\r\n"));
}

#[test]
fn a_subject_with_special_characters_is_an_encoded_word() {
    let mime = built(&message("Sandi ☕ Ñandú", "teks", "html"));

    assert!(mime.contains("\r\nSubject: =?UTF-8?B?"));
    assert!(!mime.contains("☕"));
}

#[test]
fn the_body_is_multipart_alternative_with_plain_text_first_and_html_second() {
    let mime = built(&message("s", "isi teks", "<p>isi html</p>"));

    assert!(mime.contains(
        "Content-Type: multipart/alternative; boundary=\"pandu-0123456789abcdef0123456789abcdef\""
    ));
    let plain = mime
        .find("Content-Type: text/plain; charset=utf-8")
        .unwrap();
    let html = mime.find("Content-Type: text/html; charset=utf-8").unwrap();
    assert!(plain < html);
    assert!(mime.find("isi teks").unwrap() < mime.find("<p>isi html</p>").unwrap());
    assert_eq!(
        mime.matches("Content-Transfer-Encoding: quoted-printable")
            .count(),
        2
    );
}

#[test]
fn the_boundary_opens_both_parts_and_closes_the_message() {
    let mime = built(&message("s", "a", "b"));
    let boundary = "--pandu-0123456789abcdef0123456789abcdef";

    assert_eq!(mime.matches(&format!("\r\n{boundary}\r\n")).count(), 2);
    assert!(mime.ends_with(&format!("\r\n{boundary}--\r\n")));
}

#[test]
fn every_line_ends_with_crlf_and_non_ascii_text_is_escaped_in_the_body() {
    let mime = built(&message("s", "Halo Ñandú\nbaris dua", "<p>é</p>"));

    assert!(!mime.replace("\r\n", "").contains('\n'));
    assert!(mime.is_ascii());
    assert!(mime.contains("Halo =C3=91and=C3=BA\r\nbaris dua"));
}

#[test]
fn a_dotted_line_in_the_body_survives_for_dot_stuffing_later() {
    let mime = built(&message("s", "satu\n.dua", "b"));

    assert!(mime.contains("\r\n.dua\r\n"));
}

#[test]
fn each_message_gets_its_own_id_and_boundary() {
    let sent_at = Utc
        .with_ymd_and_hms(2026, 12, 18, 9, 30, 0)
        .single()
        .unwrap();
    let message = message("s", "a", "b");

    let first = build("noreply@pandu.id", &message, sent_at, Uuid::from_u128(1));
    let second = build("noreply@pandu.id", &message, sent_at, Uuid::from_u128(2));

    assert_ne!(first, second);
}

#[test]
fn a_sender_without_a_domain_still_gets_a_usable_message_id() {
    let sent_at = Utc
        .with_ymd_and_hms(2026, 12, 18, 9, 30, 0)
        .single()
        .unwrap();

    let mime = build("tanpa-domain", &message("s", "a", "b"), sent_at, UNIQUE);

    assert!(mime.contains("@pandu.local>"));
}
