use pandu_domain::area::Profile;
use pandu_presentation::area::dto::ProfileCode;
use serde_json::json;

#[test]
fn each_profile_serializes_to_the_name_the_query_accepts() {
    for profile in Profile::ALL {
        let name = serde_json::to_value(ProfileCode::from(profile)).expect("serializes");

        assert_eq!(name, json!(profile.as_str()));
    }
}
