use pandu_domain::ports::EmailMessage;
use pandu_domain::user::Email;

use super::layout::{Button, GREETING, Page, render};

pub const PASSWORD_CHANGED_SUBJECT: &str = "Kata sandi PANDU-mu sudah diubah";
const BUTTON_LABEL: &str = "Atur ulang kata sandi";
const CHANGED: &str = "Kata sandi akun PANDU-mu baru saja diubah. Semua perangkat yang tadinya masuk sudah dikeluarkan, jadi masuk lagi dengan kata sandi yang baru.";
const NOTHING_TO_DO: &str = "Kalau memang kamu yang mengubahnya, tidak ada yang perlu dilakukan.";
const UNKNOWN_CHANGE_TEXT: &str =
    "Kalau bukan kamu yang mengubahnya, atur ulang kata sandi sekarang lewat tautan ini:";
const UNKNOWN_CHANGE_HTML: &str = "Kalau bukan kamu yang mengubahnya, tekan tombol di atas untuk mengatur ulang kata sandi sekarang.";

#[must_use]
pub fn password_changed_message(to: &Email, forgot_link: &str) -> EmailMessage {
    let greeting = GREETING;
    let text = format!(
        "{greeting}\n\n{CHANGED}\n\n{NOTHING_TO_DO}\n\n{UNKNOWN_CHANGE_TEXT}\n{forgot_link}\n\nTim PANDU\n"
    );
    let paragraphs = [greeting, CHANGED, NOTHING_TO_DO].map(str::to_owned);
    let html = render(&Page {
        heading: PASSWORD_CHANGED_SUBJECT,
        paragraphs: &paragraphs,
        button: Some(Button {
            label: BUTTON_LABEL,
            url: forgot_link,
        }),
        footer: UNKNOWN_CHANGE_HTML,
    });
    EmailMessage {
        to: to.clone(),
        subject: PASSWORD_CHANGED_SUBJECT.to_owned(),
        text,
        html,
    }
}
