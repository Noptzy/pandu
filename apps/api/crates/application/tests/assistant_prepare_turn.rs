use pandu_application::assistant::limits::{MESSAGE_MAX_CHARS, OWNER_LIMIT, VISITOR_LIMIT};
use pandu_application::assistant::{AssistantError, Caller, InvalidTurn, Turn, TurnCommand};
use pandu_application::auth::AuthenticatedOwner;
use pandu_domain::StorageError;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::{AssistantWorld, VISITOR_ADDRESS, assistant_world};
use pandu_testkit::decision_world::owner;
use uuid::Uuid;

fn said(message: &str) -> TurnCommand {
    TurnCommand {
        message: message.to_owned(),
        ..TurnCommand::default()
    }
}

async fn prepare(
    world: &AssistantWorld,
    owner: Option<AuthenticatedOwner>,
    command: TurnCommand,
) -> Result<Turn, AssistantError> {
    let caller = Caller {
        owner,
        address: VISITOR_ADDRESS.to_owned(),
    };
    world.prepare().execute(caller, command).await
}

#[tokio::test]
async fn bad_input_is_refused_before_the_allowance_is_spent() {
    let world = assistant_world(FakeModel::unconfigured());
    let too_long = "a".repeat(MESSAGE_MAX_CHARS + 1);
    let cases = [
        (said("   "), InvalidTurn::EmptyMessage),
        (said(&too_long), InvalidTurn::MessageTooLong),
        (
            TurnCommand {
                profile: Some("salon".to_owned()),
                ..said("halo")
            },
            InvalidTurn::UnknownProfile,
        ),
        (
            TurnCommand {
                conversation_id: Some("bukan-uuid".to_owned()),
                ..said("halo")
            },
            InvalidTurn::BadConversation,
        ),
    ];

    for (command, issue) in cases {
        let refused = prepare(&world, None, command).await;

        assert_eq!(refused, Err(AssistantError::Invalid(issue)));
    }
    assert_eq!(world.limiter.hits(VISITOR_LIMIT.bucket, VISITOR_ADDRESS), 0);
}

#[tokio::test]
async fn a_visitor_is_limited_per_address() {
    let world = assistant_world(FakeModel::unconfigured());

    for _ in 0..VISITOR_LIMIT.max_hits {
        prepare(&world, None, said("halo")).await.unwrap();
    }
    let blocked = prepare(&world, None, said("halo")).await;

    assert_eq!(
        blocked,
        Err(AssistantError::RateLimited {
            retry_after: VISITOR_LIMIT.window
        })
    );
    prepare(&world, Some(owner(1)), said("halo")).await.unwrap();
    let business = owner(1).business_id.to_string();
    assert_eq!(world.limiter.hits(OWNER_LIMIT.bucket, &business), 1);
}

#[tokio::test]
async fn a_conversation_of_another_business_is_not_found() {
    let world = assistant_world(FakeModel::unconfigured());
    let mine = prepare(&world, Some(owner(1)), said("halo")).await.unwrap();
    let command = TurnCommand {
        conversation_id: Some(mine.conversation_id.to_string()),
        ..said("halo")
    };

    let stolen = prepare(&world, Some(owner(2)), command.clone()).await;

    assert_eq!(stolen, Err(AssistantError::ConversationNotFound));
    let visitor = prepare(&world, None, command).await.unwrap();
    assert_eq!(visitor.history, []);
}

#[tokio::test]
async fn a_visitor_opens_no_stored_conversation() {
    let world = assistant_world(FakeModel::unconfigured());

    let turn = prepare(&world, None, said("  halo  ")).await.unwrap();

    assert_eq!(turn.message, "halo");
    assert_ne!(turn.conversation_id, Uuid::nil());
    assert_eq!(world.conversations.conversations(), []);
}

#[tokio::test]
async fn a_broken_limiter_is_an_infrastructure_error() {
    let world = assistant_world(FakeModel::unconfigured());
    world.limiter.fail_with(StorageError::Unavailable);

    let failed = prepare(&world, None, said("halo")).await;

    assert_eq!(
        failed,
        Err(AssistantError::Infrastructure(StorageError::Unavailable))
    );
}
