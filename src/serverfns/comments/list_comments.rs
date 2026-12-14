use lemmy_client::lemmy_api_common::{
  comment::{CommentView, GetComments},
  PagedResponse,
};
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerFnError};

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn list_comments(body: GetComments) -> Result<PagedResponse<CommentView>, ServerFnError> {
  use crate::utils::get_client_and_session;

  let (client, _) = get_client_and_session().await?;

  client
    .list_comments(body)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}
