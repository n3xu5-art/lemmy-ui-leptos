use crate::utils::types::ServerActionFn;
use lemmy_client::lemmy_api_common::post::{PostId, PostResponse};
use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn save_post(id: PostId, save: bool) -> Result<PostResponse, ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::post::actions::SavePost as SavePostBody;
  let (client, _) = get_client_and_session().await?;

  client
    .save_post(SavePostBody { post_id: id, save })
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

pub fn create_save_post_action() -> ServerAction<SavePost> {
  ServerAction::new()
}

impl ServerActionFn for SavePost {
  type Out = PostResponse;
}
