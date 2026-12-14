use crate::{host::get_client, utils::GetJwt};
use actix_session::Session;
use lemmy_client::LemmyClient;
use leptos::prelude::{server_fn::error::NoCustomError, ServerFnError};
use leptos_actix::extract;

/// Gets the request's session, and a client that acts as the signed-in user if there is one.
///
/// Lemmy 1.0's client carries the JWT in its own headers, so each request gets its own client
/// instead of sharing one: a shared client would leak one user's token into another's request.
///
/// Today that means a new HTTP connection pool per request, because `LemmyClient` isn't `Clone`.
/// Once it is (LemmyNet/lemmy-client-rs, `#[derive(Clone)]`), clone one shared client here
/// instead: clones share the pool and get their own headers.
pub async fn get_client_and_session() -> Result<(LemmyClient, Session), ServerFnError> {
  let session: Session = extract().await?;
  let mut client = get_client();

  if let Some(jwt) = session.get_jwt()? {
    client
      .set_jwt(&jwt)
      .map_err(|e| ServerFnError::<NoCustomError>::ServerError(e.to_string()))?;
  }

  Ok((client, session))
}
