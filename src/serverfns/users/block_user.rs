use lemmy_client::lemmy_api_common::person::{PersonId, PersonResponse};
use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn block_user(id: PersonId, block: bool) -> Result<PersonResponse, ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::person::actions::BlockPerson;
  let (client, _) = get_client_and_session().await?;

  client
    .block_person(BlockPerson {
      person_id: id,
      block,
    })
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

pub fn create_block_user_action() -> ServerAction<BlockUser> {
  ServerAction::new()
}
