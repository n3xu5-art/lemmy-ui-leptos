pub use lemmy_client::lemmy_api_common::community::{
  actions::CreateCommunity as CreateCommunityBody,
  CommunityResponse,
};
use leptos::prelude::{server, server_fn::codec::PostUrl, ServerFnError};

#[server(prefix = "/serverfn", input = PostUrl)]
pub async fn create_community(
  body: CreateCommunityBody,
) -> Result<CommunityResponse, ServerFnError> {
  use crate::utils::get_client_and_session;

  let (client, _) = get_client_and_session().await?;

  client
    .create_community(body)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}
