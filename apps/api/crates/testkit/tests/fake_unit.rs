use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pandu_testkit::FakeUnit;

fn counting_unit() -> (FakeUnit, Arc<AtomicUsize>) {
    let runs = Arc::new(AtomicUsize::new(0));
    let mut unit = FakeUnit::default();
    let seen = Arc::clone(&runs);
    unit.on_commit(move || {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    (unit, runs)
}

#[test]
fn effects_happen_only_on_commit() {
    let (unit, runs) = counting_unit();

    assert_eq!(runs.load(Ordering::SeqCst), 0);
    unit.commit();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[test]
fn a_dropped_unit_loses_its_effects() {
    let (unit, runs) = counting_unit();

    drop(unit);

    assert_eq!(runs.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_locked_unit_holds_the_lock_until_it_is_gone() {
    let lock = Arc::new(tokio::sync::Mutex::new(()));
    let unit = FakeUnit::locked(Arc::clone(&lock).lock_owned().await);

    assert!(lock.try_lock().is_err());
    unit.commit();
    assert!(lock.try_lock().is_ok());
}
