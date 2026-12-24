use pandu_application::auth::mail::{PASSWORD_CHANGED_SUBJECT, password_changed_message};
use pandu_domain::user::Email;

const FORGOT: &str = "https://pandu.example/lupa-kata-sandi";

fn message() -> pandu_domain::ports::EmailMessage {
    password_changed_message(&Email::parse("rani@kopisenja.id").unwrap(), FORGOT)
}

#[test]
fn the_subject_says_the_password_was_changed() {
    let message = message();

    assert_eq!(message.subject, PASSWORD_CHANGED_SUBJECT);
    assert_eq!(message.subject, "Kata sandi PANDU-mu sudah diubah");
}

#[test]
fn the_text_tells_what_happened_what_to_do_and_where_to_go_if_it_was_not_them() {
    let text = message().text;

    assert!(text.starts_with("Halo,\n"));
    assert!(text.contains("baru saja diubah"));
    assert!(text.contains("sudah dikeluarkan"));
    assert!(text.contains("tidak ada yang perlu dilakukan"));
    assert!(text.contains("Kalau bukan kamu"));
    assert!(text.contains(FORGOT));
}

#[test]
fn the_html_links_to_the_forgot_page() {
    let html = message().html;

    assert!(html.contains(&format!("href=\"{FORGOT}\"")));
    assert!(html.contains(">Halo,</p>"));
}
