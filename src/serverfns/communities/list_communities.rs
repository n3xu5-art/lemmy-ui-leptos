use lemmy_client::lemmy_api_common::{
  community::{CommunityView, ListCommunities as ListCommunitiesBody},
  PagedResponse,
};
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerFnError};

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn list_communities(
  body: ListCommunitiesBody,
) -> Result<PagedResponse<CommunityView>, ServerFnError> {
  use crate::utils::get_client_and_session;

  let (client, _) = get_client_and_session().await?;

  client
    .list_communities(body)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}
