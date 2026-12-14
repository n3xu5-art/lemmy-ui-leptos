use crate::ui::components::{login::login_form::LoginForm, oauth::oauth_providers::OauthProviders};
use leptos::prelude::*;

#[component]
pub fn LoginPage() -> impl IntoView {
  view! {
    <main class="max-w-(--breakpoint-sm) mx-auto max-w-(--breakpoint-md) p-3">
      <OauthProviders />
      <LoginForm />
    </main>
  }
}
