use lemmy_client::lemmy_api_common::account::auth::CaptchaResponse;
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerFnError};

/// A new captcha (image and audio), or none when the instance doesn't use them.
#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn get_captcha() -> Result<Option<CaptchaResponse>, ServerFnError> {
  use crate::utils::get_client_and_session;

  let (client, _) = get_client_and_session().await?;

  client
    .get_captcha()
    .await
    .map(|response| response.ok)
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}
