use pandu_domain::user::Email;
use pandu_infrastructure::auth::lockout_keys::{
    account_failures_key, account_lock_key, client_failures_key, client_index_key, client_lock_key,
    digest_of, failures_prefix, lock_prefix,
};

fn email(text: &str) -> Email {
    Email::parse(text).unwrap()
}

#[test]
fn keys_use_the_normalized_email_digest_only() {
    let upper = email("RANI@Kopi.ID");
    let lower = email("rani@kopi.id");

    assert_eq!(account_failures_key(&upper), account_failures_key(&lower));
    assert_eq!(account_lock_key(&upper), account_lock_key(&lower));
    assert_ne!(account_failures_key(&upper), account_lock_key(&upper));
    for key in [
        account_failures_key(&upper),
        account_lock_key(&upper),
        client_index_key(&upper),
        client_lock_key(&upper, "203.0.113.7"),
    ] {
        assert!(
            !key.contains("rani") && !key.contains("203.0.113.7"),
            "{key}"
        );
        assert!(key.starts_with("pandu:lockout:v2:"), "{key}");
    }
}

#[test]
fn client_keys_hang_under_the_account_prefix_so_one_reset_can_find_them() {
    let target = email("rani@kopi.id");
    let digest = digest_of("203.0.113.7");

    assert_eq!(
        client_failures_key(&target, "203.0.113.7"),
        format!("{}{digest}", failures_prefix(&target))
    );
    assert_eq!(
        client_lock_key(&target, "203.0.113.7"),
        format!("{}{digest}", lock_prefix(&target))
    );
    assert_ne!(
        client_lock_key(&target, "203.0.113.7"),
        client_lock_key(&target, "203.0.113.8")
    );
}
