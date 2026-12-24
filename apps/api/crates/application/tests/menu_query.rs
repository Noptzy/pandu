use pandu_application::menu::{MenuListInput, MenuQueryIssue, MenuSelection};
use pandu_application::paging::PageError;

fn issue(input: &MenuListInput) -> MenuQueryIssue {
    MenuSelection::parse(input).expect_err("the query is wrong")
}

#[test]
fn every_wrong_parameter_is_named() {
    let search = MenuListInput {
        search: Some("k".repeat(101)),
        ..MenuListInput::default()
    };
    let category = MenuListInput {
        category: Some("barang".to_owned()),
        ..MenuListInput::default()
    };
    let sort = MenuListInput {
        sort: Some("price; DROP TABLE menu_item".to_owned()),
        ..MenuListInput::default()
    };
    let order = MenuListInput {
        order: Some("naik".to_owned()),
        ..MenuListInput::default()
    };
    let page = MenuListInput {
        page_size: Some(11),
        ..MenuListInput::default()
    };

    assert_eq!(issue(&search), MenuQueryIssue::Search);
    assert_eq!(issue(&category), MenuQueryIssue::Category);
    assert_eq!(issue(&sort), MenuQueryIssue::Sort);
    assert_eq!(issue(&order), MenuQueryIssue::Order);
    assert_eq!(issue(&page), MenuQueryIssue::Page(PageError::Size));
}

#[test]
fn a_hundred_characters_of_search_are_still_accepted() {
    let input = MenuListInput {
        search: Some(format!("  {}  ", "é".repeat(100))),
        ..MenuListInput::default()
    };

    assert!(MenuSelection::parse(&input).is_ok());
}
