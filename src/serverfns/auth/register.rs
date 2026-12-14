use leptos::prelude::*;

/// Query parameter the sign-up page reads after a sign-up that needs another step first.
pub const SIGNUP_PENDING_PARAM: &str = "pending";
pub const PENDING_VERIFY_EMAIL: &str = "verify_email";
pub const PENDING_APPLICATION: &str = "application";

/// Signs up. Works as a plain HTML form: with an account ready it signs in and goes home,
/// otherwise it goes back to the sign-up page saying what happens next.
#[server(prefix = "/serverfn")]
#[allow(clippy::too_many_arguments)]
pub async fn register(
  username: String,
  password: String,
  password_verify: String,
  email: Option<String>,
  answer: Option<String>,
  captcha_uuid: Option<String>,
  captcha_answer: Option<String>,
  honeypot: Option<String>,
  // An invitation code, when the instance only takes invited members.
  token: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::{constants::AUTH_COOKIE, utils::get_client_and_session};
  use lemmy_client::lemmy_api_common::account::auth::Register;
  use leptos::server_fn::error::NoCustomError;
  use leptos_actix::redirect;

  // A form sends an empty field for anything left blank; Lemmy wants it left out.
  let filled = |value: Option<String>| value.filter(|value| !value.trim().is_empty());

  let (client, session) = get_client_and_session().await?;
  let response = client
    .register_account(Register {
      username,
      password: password.into(),
      password_verify: password_verify.into(),
      email: filled(email).map(Into::into),
      answer: filled(answer),
      captcha_uuid: filled(captcha_uuid),
      captcha_answer: filled(captcha_answer),
      honeypot: filled(honeypot),
      token: filled(token),
      ..Default::default()
    })
    .await
    .map_err(|e| ServerFnError::<NoCustomError>::ServerError(e.to_string()))?;

  if let Some(jwt) = response.jwt {
    session.insert(AUTH_COOKIE, jwt.into_inner())?;
    redirect("/");
  } else {
    let pending = if response.verify_email_sent {
      PENDING_VERIFY_EMAIL
    } else {
      PENDING_APPLICATION
    };
    redirect(&format!("/signup?{SIGNUP_PENDING_PARAM}={pending}"));
  }

  Ok(())
}

pub fn create_register_action() -> ServerAction<Register> {
  ServerAction::new()
}
