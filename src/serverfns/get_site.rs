use lemmy_client::lemmy_api_common::{account::MyUserInfo, site::GetSiteResponse};
use leptos::prelude::{server_fn::codec::GetUrl, *};
use serde::{Deserialize, Serialize};

/// The site, and the signed-in user if there is one.
///
/// Lemmy 1.0 moved the user out of `GetSiteResponse` into its own endpoint; the UI wants both
/// together, so they're fetched together.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteResponse {
  pub site: GetSiteResponse,
  pub my_user: Option<MyUserInfo>,
}

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn get_site() -> Result<SiteResponse, ServerFnError> {
  use crate::utils::{get_client_and_session, GetJwt};
  use leptos::server_fn::error::NoCustomError;

  let (client, session) = get_client_and_session().await?;
  let signed_in = session.get_jwt()?.is_some();

  let (site, my_user) = if signed_in {
    let (site, my_user) = tokio::join!(client.get_site(), client.get_current_user());
    // Without the user the page still works, signed out, so this isn't an error for the page.
    // But it is unexpected with a session, so say why (the error never contains the token).
    let my_user = my_user
      .inspect_err(|e| leptos::logging::warn!("signed in, but could not fetch the user: {e}"))
      .ok();
    (site, my_user)
  } else {
    (client.get_site().await, None)
  };

  Ok(SiteResponse {
    site: site.map_err(|e| ServerFnError::<NoCustomError>::ServerError(e.to_string()))?,
    my_user,
  })
}
