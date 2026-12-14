use lemmy_client::lemmy_api_common::post::{GetPost as GetPostBody, GetPostResponse};
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerFnError};

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn get_post(body: GetPostBody) -> Result<GetPostResponse, ServerFnError> {
  use crate::utils::get_client_and_session;

  let (client, _) = get_client_and_session().await?;

  client
    .get_post(body)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}
