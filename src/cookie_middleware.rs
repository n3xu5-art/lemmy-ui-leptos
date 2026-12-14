use crate::constants::AUTH_COOKIE;
use actix_session::{
  config::{CookieContentSecurity, PersistentSession},
  storage::CookieSessionStore,
  SessionMiddleware,
};
use actix_web::cookie::{Key, SameSite};
/// The key that encrypts the session cookie and the sign-in flow cookie.
pub fn session_key() -> Key {
  Key::from(&[0; 64]) // TODO: The key should definitely be read from a config value for production
}

pub fn cookie_middleware() -> SessionMiddleware<CookieSessionStore> {
  let debug_mode = cfg!(debug_assertions);

  SessionMiddleware::builder(CookieSessionStore::default(), session_key())
    .cookie_name(AUTH_COOKIE.into())
    .cookie_secure(!debug_mode)
    .session_lifecycle(PersistentSession::default())
    .cookie_same_site(if debug_mode {
      SameSite::Lax
    } else {
      SameSite::Strict
    })
    .cookie_content_security(CookieContentSecurity::Private)
    .cookie_http_only(true)
    .build()
}
