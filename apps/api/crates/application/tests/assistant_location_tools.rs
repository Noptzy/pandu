use pandu_application::assistant::ToolContext;
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use pandu_testkit::decision_world::owner;

fn names(context: &ToolContext) -> Vec<String> {
    assistant_world(FakeModel::unconfigured())
        .tools()
        .declarations(context)
        .into_iter()
        .map(|tool| tool.name)
        .collect()
}

#[test]
fn an_owner_gets_seven_read_tools_and_three_approval_tools() {
    let context = ToolContext {
        owner: Some(owner(1)),
        profile: Profile::Coffee,
    };

    assert_eq!(
        names(&context),
        [
            "find_areas",
            "score_areas",
            "compare_areas",
            "explain_area",
            "save_watchlist",
            "read_sales",
            "compute_production_priority",
            "check_stock",
            "save_production_plan",
            "delete_duplicate_sales"
        ]
    );
}

#[test]
fn a_visitor_gets_no_write_tool() {
    let context = ToolContext {
        owner: None,
        profile: Profile::Coffee,
    };

    assert_eq!(
        names(&context),
        ["find_areas", "score_areas", "compare_areas", "explain_area"]
    );
}

#[test]
fn every_tool_has_a_name_the_model_accepts_and_an_indonesian_description() {
    let context = ToolContext {
        owner: Some(owner(1)),
        profile: Profile::Coffee,
    };

    for tool in assistant_world(FakeModel::unconfigured())
        .tools()
        .declarations(&context)
    {
        assert!(
            tool.name
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch == '_')
        );
        let indonesian = ["kecamatan", "penjualan", "produksi", "menu"];
        assert!(
            indonesian
                .iter()
                .any(|word| tool.description.contains(word)),
            "{}",
            tool.name
        );
        assert_eq!(tool.parameters["type"], "object");
    }
}
