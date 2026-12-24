use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use pandu_domain::user::Email;
use pandu_testkit::FakeEmailSender;

fn message(subject: &str) -> EmailMessage {
    EmailMessage {
        to: Email::parse("rani@kopisenja.id").unwrap(),
        subject: subject.to_owned(),
        text: "isi".to_owned(),
        html: "<p>isi</p>".to_owned(),
    }
}

#[tokio::test]
async fn records_what_it_sent_and_counts_attempts() {
    let sender = FakeEmailSender::default();

    sender.send(&message("satu")).await.unwrap();
    sender.send(&message("dua")).await.unwrap();

    assert_eq!(sender.attempts(), 2);
    let subjects: Vec<String> = sender.sent().into_iter().map(|sent| sent.subject).collect();
    assert_eq!(subjects, ["satu", "dua"]);
}

#[tokio::test]
async fn a_one_off_failure_is_counted_but_not_recorded_and_then_clears() {
    let sender = FakeEmailSender::default();
    sender.fail_next_with(EmailError::Rejected);

    assert_eq!(
        sender.send(&message("gagal")).await,
        Err(EmailError::Rejected)
    );
    assert_eq!(sender.send(&message("ok")).await, Ok(()));

    assert_eq!(sender.attempts(), 2);
    assert_eq!(sender.sent().len(), 1);
}

#[tokio::test]
async fn a_standing_failure_keeps_failing() {
    let sender = FakeEmailSender::default();
    sender.fail_always_with(EmailError::TimedOut);

    for _ in 0..3 {
        assert_eq!(sender.send(&message("x")).await, Err(EmailError::TimedOut));
    }

    assert_eq!(sender.sent().len(), 0);
    assert_eq!(sender.attempts(), 3);
}

#[tokio::test]
async fn clones_share_the_same_mailbox() {
    let sender = FakeEmailSender::default();
    let copy = sender.clone();

    copy.send(&message("lewat salinan")).await.unwrap();

    assert_eq!(sender.sent().len(), 1);
}
