//! Signing in through an OAuth/OIDC provider without JavaScript.
//!
//! The whole exchange happens on this server: a plain link starts it, the provider sends the
//! browser back to `/oauth/callback`, and the server finishes it with Lemmy. The PKCE verifier
//! and the `state` never reach the browser in readable form: they travel in an encrypted,
//! short-lived cookie of their own. (Not in the session: that cookie is `SameSite=Strict`, so the
//! browser leaves it off the provider's cross-site redirect back to us.)

use lemmy_client::lemmy_api_common::oauth::OAuthProviderId;
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerFnError};

/// Query parameter saying why a provider sign-in failed (on the login and username pages).
pub const OAUTH_ERROR_PARAM: &str = "oauth_error";

/// The longest application answer a provider sign-in can carry. It rides in the flow cookie,
/// and browsers drop cookies over about 4 KB: 500 characters stay under 2 KB in any script.
pub const OAUTH_MAX_ANSWER_CHARS: usize = 500;

/// Why a provider sign-in didn't finish, as carried in [`OAUTH_ERROR_PARAM`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OauthError {
  /// No flow cookie: too slow, already used, or started in another browser or tab.
  Expired,
  Denied,
  /// The callback doesn't match the flow this browser started.
  Invalid,
  Failed,
  RegistrationClosed,
  UsernameTaken,
  UsernameInvalid,
  AnswerTooLong,
}

impl OauthError {
  const ALL: [Self; 8] = [
    Self::Expired,
    Self::Denied,
    Self::Invalid,
    Self::Failed,
    Self::RegistrationClosed,
    Self::UsernameTaken,
    Self::UsernameInvalid,
    Self::AnswerTooLong,
  ];

  pub fn as_param(self) -> &'static str {
    match self {
      Self::Expired => "expired",
      Self::Denied => "denied",
      Self::Invalid => "invalid",
      Self::Failed => "failed",
      Self::RegistrationClosed => "registration_closed",
      Self::UsernameTaken => "username_taken",
      Self::UsernameInvalid => "username_invalid",
      Self::AnswerTooLong => "answer_too_long",
    }
  }

  /// Anything unrecognised reads as `Failed`: the parameter comes from the URL.
  pub fn from_param(value: &str) -> Self {
    Self::ALL
      .into_iter()
      .find(|error| error.as_param() == value)
      .unwrap_or(Self::Failed)
  }
}

/// Starts signing in with a provider. A plain link: `/serverfn/oauth_start?provider_id=1`.
#[server(prefix = "/serverfn", endpoint = "oauth_start", input = GetUrl)]
pub async fn oauth_start(provider_id: OAuthProviderId) -> Result<(), ServerFnError> {
  flow::start(provider_id, None, None).await;
  Ok(())
}

/// Starts again for a first-time user, with the username (and application answer) they chose.
#[server(prefix = "/serverfn", endpoint = "oauth_start_new_account")]
pub async fn oauth_start_new_account(
  provider_id: OAuthProviderId,
  username: String,
  answer: Option<String>,
) -> Result<(), ServerFnError> {
  /// Lemmy's own limit is lower (20 by default); this only keeps the cookie small.
  const OAUTH_MAX_USERNAME_CHARS: usize = 64;

  let answer = answer.filter(|answer| !answer.trim().is_empty());
  if answer
    .as_ref()
    .is_some_and(|answer| answer.chars().count() > OAUTH_MAX_ANSWER_CHARS)
  {
    flow::choose_again(provider_id, OauthError::AnswerTooLong);
  } else if username.chars().count() > OAUTH_MAX_USERNAME_CHARS {
    flow::choose_again(provider_id, OauthError::UsernameInvalid);
  } else {
    flow::start(provider_id, Some(username), answer).await;
  }
  Ok(())
}

/// The provider sends the browser here. Lemmy only accepts this exact path as the redirect.
#[server(prefix = "/oauth", endpoint = "callback", input = GetUrl)]
pub async fn oauth_callback(
  code: Option<String>,
  state: Option<String>,
  error: Option<String>,
) -> Result<(), ServerFnError> {
  flow::finish(code, state, error).await;
  Ok(())
}

#[cfg(feature = "ssr")]
mod flow {
  use super::{OauthError, OAUTH_ERROR_PARAM};
  use crate::{
    constants::AUTH_COOKIE,
    cookie_middleware::session_key,
    host::get_client,
    serverfns::auth::{PENDING_APPLICATION, PENDING_VERIFY_EMAIL, SIGNUP_PENDING_PARAM},
    utils::get_client_and_session,
  };
  use actix_web::{
    cookie::{time::Duration, Cookie, CookieJar, SameSite},
    http::header::{HeaderValue, SET_COOKIE},
    HttpRequest,
  };
  use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
  use lemmy_client::lemmy_api_common::{
    error::LemmyErrorType,
    oauth::{AuthenticateWithOauth, OAuthProviderId},
    site::GetSiteResponse,
  };
  use leptos::prelude::{expect_context, ServerFnError};
  use leptos_actix::{extract, redirect, ResponseOptions};
  use serde::{Deserialize, Serialize};
  use sha2::{Digest, Sha256};

  const FLOW_COOKIE: &str = "oauth_flow";
  /// Where a first-time user picks a username before signing in with a provider.
  const OAUTH_USERNAME_PATH: &str = "/oauth/username";
  /// How long someone has at the provider before the flow expires.
  const FLOW_MINUTES: i64 = 10;

  /// What the callback needs to finish, kept encrypted in `FLOW_COOKIE`.
  #[derive(Serialize, Deserialize)]
  struct Flow {
    provider_id: OAuthProviderId,
    state: String,
    pkce_verifier: Option<String>,
    username: Option<String>,
    answer: Option<String>,
  }

  /// PKCE S256: the challenge sent to the provider for the verifier kept here.
  pub(super) fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
  }

  fn random_token() -> Result<String, ServerFnError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
  }

  /// This instance's callback URL; Lemmy compares it with its own hostname, exactly.
  fn callback_url(site: &GetSiteResponse) -> String {
    let ap_id = site.site_view.site.ap_id.to_string();
    format!("{}/oauth/callback", ap_id.trim_end_matches('/'))
  }

  fn set_flow_cookie(value: Option<&Flow>) -> Result<(), ServerFnError> {
    let mut jar = CookieJar::new();
    let cookie = match value {
      Some(flow) => Cookie::build(
        FLOW_COOKIE,
        serde_json::to_string(flow).map_err(|e| ServerFnError::new(e.to_string()))?,
      )
      .max_age(Duration::minutes(FLOW_MINUTES)),
      // Spent or stale: replace it with an empty one that expires at once.
      None => Cookie::build(FLOW_COOKIE, "").max_age(Duration::ZERO),
    }
    .path("/")
    .http_only(true)
    .secure(!cfg!(debug_assertions))
    // Lax, not Strict: it has to come back on the provider's redirect.
    .same_site(SameSite::Lax)
    .finish();
    jar.private_mut(&session_key()).add(cookie);

    let response = expect_context::<ResponseOptions>();
    for cookie in jar.delta() {
      let value = HeaderValue::from_str(&cookie.encoded().to_string())
        .map_err(|e| ServerFnError::new(e.to_string()))?;
      response.append_header(SET_COOKIE, value);
    }
    Ok(())
  }

  async fn take_flow_cookie() -> Option<Flow> {
    let request: HttpRequest = extract().await.ok()?;
    let cookie = request.cookie(FLOW_COOKIE)?;
    let mut jar = CookieJar::new();
    jar.add_original(cookie);
    let flow = jar.private(&session_key()).get(FLOW_COOKIE)?;
    // One use only, whatever happens next.
    set_flow_cookie(None).ok()?;
    serde_json::from_str(flow.value()).ok()
  }

  /// Sends the browser to the provider, or to the login page saying why it couldn't.
  pub async fn start(
    provider_id: OAuthProviderId,
    username: Option<String>,
    answer: Option<String>,
  ) {
    if let Err(error) = try_start(provider_id, username, answer).await {
      leptos::logging::warn!(
        "couldn't start sign-in with provider {}: {error}",
        provider_id.0
      );
      fail(OauthError::Failed);
    }
  }

  async fn try_start(
    provider_id: OAuthProviderId,
    username: Option<String>,
    answer: Option<String>,
  ) -> Result<(), ServerFnError> {
    let client = get_client();
    let site = client
      .get_site()
      .await
      .map_err(|e| ServerFnError::new(e.to_string()))?;
    let redirect_uri = callback_url(&site);
    let provider = site
      .oauth_providers
      .into_iter()
      .find(|provider| provider.id == provider_id)
      .ok_or_else(|| ServerFnError::new("no such sign-in provider"))?;

    let state = random_token()?;
    let pkce_verifier = provider.use_pkce.then(random_token).transpose()?;

    let mut url = provider.authorization_endpoint.inner().clone();
    {
      let mut query = url.query_pairs_mut();
      query
        .append_pair("response_type", "code")
        .append_pair("client_id", &provider.client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("scope", &provider.scopes)
        .append_pair("state", &state)
        // Lemmy reads the user from the userinfo endpoint and never sees the ID token, so the
        // nonce isn't checked here; some providers (n3xu5's among them) require one anyway.
        .append_pair("nonce", &random_token()?);
      if let Some(verifier) = &pkce_verifier {
        query
          .append_pair("code_challenge", &pkce_challenge(verifier))
          .append_pair("code_challenge_method", "S256");
      }
    }

    set_flow_cookie(Some(&Flow {
      provider_id,
      state,
      pkce_verifier,
      username,
      answer,
    }))?;
    redirect(url.as_str());
    Ok(())
  }

  /// Ends on the login page, saying why.
  fn fail(error: OauthError) {
    redirect(&format!("/login?{OAUTH_ERROR_PARAM}={}", error.as_param()));
  }

  /// Back to choosing a username, saying why.
  pub fn choose_again(provider_id: OAuthProviderId, error: OauthError) {
    redirect(&format!(
      "{OAUTH_USERNAME_PATH}?provider_id={}&{OAUTH_ERROR_PARAM}={}",
      provider_id.0,
      error.as_param()
    ));
  }

  pub async fn finish(code: Option<String>, state: Option<String>, error: Option<String>) {
    let Some(flow) = take_flow_cookie().await else {
      return fail(OauthError::Expired);
    };
    if error.is_some() {
      return fail(OauthError::Denied);
    }
    let (Some(code), Some(state)) = (code, state) else {
      return fail(OauthError::Invalid);
    };
    // The callback must answer the request this browser started.
    if state != flow.state {
      return fail(OauthError::Invalid);
    }

    let Ok((client, session)) = get_client_and_session().await else {
      return fail(OauthError::Failed);
    };
    let Ok(site) = client.get_site().await else {
      return fail(OauthError::Failed);
    };
    let Ok(redirect_uri) = callback_url(&site).parse() else {
      return fail(OauthError::Failed);
    };

    let response = client
      .authenticate_with_oauth(AuthenticateWithOauth {
        code,
        oauth_provider_id: flow.provider_id,
        redirect_uri,
        username: flow.username,
        answer: flow.answer,
        pkce_code_verifier: flow.pkce_verifier,
        show_nsfw: None,
        stay_logged_in: None,
      })
      .await;

    match response {
      Ok(response) => match response.jwt {
        Some(jwt) => {
          if session.insert(AUTH_COOKIE, jwt.into_inner()).is_err() {
            return fail(OauthError::Failed);
          }
          redirect("/");
        }
        None => {
          let pending = if response.verify_email_sent {
            PENDING_VERIFY_EMAIL
          } else {
            PENDING_APPLICATION
          };
          redirect(&format!("/signup?{SIGNUP_PENDING_PARAM}={pending}"));
        }
      },
      // A first sign-in that creates an account. Lemmy has already used the code, so the user
      // picks a username and goes through the provider once more.
      Err(
        LemmyErrorType::RegistrationUsernameRequired
        | LemmyErrorType::RegistrationApplicationAnswerRequired,
      ) => redirect(&format!(
        "{OAUTH_USERNAME_PATH}?provider_id={}",
        flow.provider_id.0
      )),
      // The username they chose can't be used: back to choose another, saying why.
      Err(LemmyErrorType::UsernameAlreadyTaken) => {
        choose_again(flow.provider_id, OauthError::UsernameTaken)
      }
      Err(LemmyErrorType::InvalidName | LemmyErrorType::Slurs) => {
        choose_again(flow.provider_id, OauthError::UsernameInvalid)
      }
      Err(LemmyErrorType::OauthRegistrationClosed) => fail(OauthError::RegistrationClosed),
      Err(error) => {
        leptos::logging::warn!(
          "sign-in with provider {} failed: {error}",
          flow.provider_id.0
        );
        fail(OauthError::Failed);
      }
    }
  }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
  use super::OauthError;

  #[test]
  fn oauth_errors_round_trip() {
    for error in OauthError::ALL {
      assert_eq!(OauthError::from_param(error.as_param()), error);
    }
    assert_eq!(OauthError::from_param("<script>"), OauthError::Failed);
  }

  #[test]
  fn pkce_challenge_matches_rfc_7636() {
    // The example in RFC 7636, appendix B.
    assert_eq!(
      super::flow::pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
      "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
  }
}
