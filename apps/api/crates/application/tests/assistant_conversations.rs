use pandu_application::assistant::{AssistantCatalog, AssistantError};
use pandu_domain::StorageError;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use pandu_testkit::decision_world::owner;
use uuid::Uuid;

const COMPARE: &str = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi";

#[tokio::test]
async fn a_conversation_is_listed_by_its_first_question_and_read_back_whole() {
    let world = assistant_world(FakeModel::unconfigured());
    world.ask(Some(owner(1)), COMPARE).await;
    let catalog = world.catalog();

    let listed = catalog.conversations(&owner(1)).await.unwrap();
    let turns = catalog.conversation(&owner(1), listed[0].id).await.unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, COMPARE);
    assert_eq!(turns[0].question, COMPARE);
    assert_eq!(turns[0].map.as_ref().unwrap().compare.len(), 3);
}

#[tokio::test]
async fn another_business_can_neither_list_nor_read_it() {
    let world = assistant_world(FakeModel::unconfigured());
    world.ask(Some(owner(1)), COMPARE).await;
    let catalog = world.catalog();
    let id = catalog.conversations(&owner(1)).await.unwrap()[0].id;

    assert_eq!(catalog.conversations(&owner(2)).await, Ok(Vec::new()));
    assert_eq!(
        catalog.conversation(&owner(2), id).await,
        Err(AssistantError::ConversationNotFound)
    );
    assert_eq!(
        catalog.conversation(&owner(1), Uuid::nil()).await,
        Err(AssistantError::ConversationNotFound)
    );
}

#[tokio::test]
async fn a_visitor_leaves_no_conversation_behind() {
    let world = assistant_world(FakeModel::unconfigured());

    world.ask(None, COMPARE).await;

    assert_eq!(world.conversations.conversations(), []);
}

#[tokio::test]
async fn a_store_that_is_down_is_reported() {
    let world = assistant_world(FakeModel::unconfigured());
    world.conversations.fail_with(StorageError::Unavailable);
    let catalog = world.catalog();

    assert_eq!(
        catalog.conversations(&owner(1)).await,
        Err(AssistantError::Infrastructure(StorageError::Unavailable))
    );
}
