use pandu_testkit::fuzz::Fuzz;

#[test]
fn the_same_seed_gives_the_same_inputs_so_a_failure_can_be_replayed() {
    let (mut first, mut second) = (Fuzz::default(), Fuzz::default());

    for _ in 0..200 {
        assert_eq!(first.text(12), second.text(12));
        assert_eq!(first.bytes(64), second.bytes(64));
    }
}

#[test]
fn the_inputs_stay_inside_their_bounds_and_cover_the_hostile_shapes() {
    let mut fuzz = Fuzz::default();
    let mut all = String::new();
    for _ in 0..2_000 {
        assert!(fuzz.bytes(16).len() <= 16);
        all.push_str(&fuzz.text(6));
    }

    for hostile in ["\0", "\r\n", "咖啡", "🙂", "%", "_", "\u{202e}"] {
        assert!(all.contains(hostile), "{hostile:?}");
    }
}
