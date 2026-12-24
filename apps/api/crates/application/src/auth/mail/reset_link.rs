use pandu_domain::ports::EmailMessage;
use pandu_domain::user::Email;

use super::layout::{Button, GREETING, Page, render};
use crate::auth::limits::RESET_TOKEN_LIFETIME;

pub const RESET_LINK_SUBJECT: &str = "Atur ulang kata sandi PANDU";
const BUTTON_LABEL: &str = "Pilih kata sandi baru";
const IGNORE_NOTE: &str =
    "Kalau bukan kamu yang meminta, abaikan saja email ini. Kata sandimu tidak berubah.";

#[must_use]
pub fn reset_link_message(to: &Email, link: &str) -> EmailMessage {
    let minutes = RESET_TOKEN_LIFETIME.num_minutes();
    let greeting = GREETING;
    let request = "Kami menerima permintaan untuk mengatur ulang kata sandi akun PANDU-mu.";
    let validity = format!("Tautan ini berlaku {minutes} menit dan hanya bisa dipakai sekali.");
    let text = format!(
        "{greeting}\n\n{request} Buka tautan ini untuk memilih kata sandi baru:\n\n{link}\n\n{validity}\n\n{IGNORE_NOTE}\n\nTim PANDU\n"
    );
    let paragraphs = [
        greeting.to_owned(),
        format!("{request} Tekan tombol di bawah untuk memilih kata sandi baru."),
        validity,
    ];
    let html = render(&Page {
        heading: RESET_LINK_SUBJECT,
        paragraphs: &paragraphs,
        button: Some(Button {
            label: BUTTON_LABEL,
            url: link,
        }),
        footer: IGNORE_NOTE,
    });
    EmailMessage {
        to: to.clone(),
        subject: RESET_LINK_SUBJECT.to_owned(),
        text,
        html,
    }
}
