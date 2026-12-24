use pandu_domain::area::Verdict;
use pandu_presentation::area::dto::VerdictCode;
use serde_json::json;

fn name_of(verdict: Verdict) -> serde_json::Value {
    serde_json::to_value(VerdictCode::from(verdict)).expect("serializes")
}

#[test]
fn every_verdict_has_its_own_snake_case_name() {
    assert_eq!(name_of(Verdict::VeryPromising), json!("very_promising"));
    assert_eq!(name_of(Verdict::Promising), json!("promising"));
    assert_eq!(
        name_of(Verdict::NeedsFieldCheck),
        json!("needs_field_check")
    );
    assert_eq!(name_of(Verdict::NotPromising), json!("not_promising"));
}

#[test]
fn the_names_are_distinct() {
    let all = [
        Verdict::VeryPromising,
        Verdict::Promising,
        Verdict::NeedsFieldCheck,
        Verdict::NotPromising,
    ];

    for (position, first) in all.iter().enumerate() {
        for second in &all[position + 1..] {
            assert_ne!(name_of(*first), name_of(*second));
        }
    }
}
