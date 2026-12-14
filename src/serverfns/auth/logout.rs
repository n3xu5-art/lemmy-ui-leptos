use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn logout() -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use leptos::server_fn::error::NoCustomError;
  let (mut client, session) = get_client_and_session().await?;

  client
    .logout()
    .await
    .map_err(|e| ServerFnError::<NoCustomError>::ServerError(e.to_string()))?;

  session.purge();
  Ok(())
}

pub fn create_logout_action() -> ServerAction<Logout> {
  ServerAction::new()
}
