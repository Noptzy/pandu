use chrono::{DateTime, Utc};
use pandu_domain::ports::EmailMessage;
use uuid::Uuid;

use super::encoded_word::encode_header;
use super::quoted_printable::encode;

const SENDER_NAME: &str = "PANDU";
const LINE_END: &str = "\r\n";
const UNKNOWN_DOMAIN: &str = "pandu.local";

fn domain_of(address: &str) -> &str {
    address
        .rsplit_once('@')
        .map_or(UNKNOWN_DOMAIN, |(_, domain)| domain)
}

fn part(content_type: &str, body: &str, boundary: &str) -> Vec<String> {
    vec![
        format!("--{boundary}"),
        format!("Content-Type: {content_type}; charset=utf-8"),
        "Content-Transfer-Encoding: quoted-printable".to_owned(),
        String::new(),
        encode(body),
    ]
}

#[must_use]
pub fn build(from: &str, message: &EmailMessage, sent_at: DateTime<Utc>, unique: Uuid) -> String {
    let boundary = format!("pandu-{}", unique.simple());
    let mut lines = vec![
        format!("Date: {}", sent_at.to_rfc2822()),
        format!("From: {SENDER_NAME} <{from}>"),
        format!("To: <{}>", message.to.as_str()),
        format!("Subject: {}", encode_header(&message.subject)),
        format!("Message-ID: <{}@{}>", unique.simple(), domain_of(from)),
        "MIME-Version: 1.0".to_owned(),
        format!("Content-Type: multipart/alternative; boundary=\"{boundary}\""),
        String::new(),
    ];
    lines.extend(part("text/plain", &message.text, &boundary));
    lines.extend(part("text/html", &message.html, &boundary));
    lines.push(format!("--{boundary}--"));
    lines.join(LINE_END) + LINE_END
}
