use lemmy_client::lemmy_api_common::{
  post::{GetPosts, PostView},
  PagedResponse,
};
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerFnError};

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn list_posts(body: GetPosts) -> Result<PagedResponse<PostView>, ServerFnError> {
  use crate::utils::get_client_and_session;

  let (client, _) = get_client_and_session().await?;

  client
    .list_posts(body)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}
