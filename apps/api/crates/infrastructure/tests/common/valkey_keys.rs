use fred::prelude::{Client, ClientLike};
use fred::types::CustomCommand;

pub async fn all_keys(client: &Client) -> Vec<String> {
    client
        .custom(CustomCommand::new_static("KEYS", None, false), vec!["*"])
        .await
        .expect("keys are listed")
}
