use lemmy_client::lemmy_api_common::{post::PostId, SuccessResponse};
use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn hide_post(id: PostId, hide: bool) -> Result<SuccessResponse, ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::post::actions::HidePost as HidePostForm;
  let (client, _) = get_client_and_session().await?;

  client
    .hide_post(HidePostForm { post_id: id, hide })
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

pub fn create_hide_post_action() -> ServerAction<HidePost> {
  ServerAction::new()
}

pub type HidePostAction = ServerAction<HidePost>;
