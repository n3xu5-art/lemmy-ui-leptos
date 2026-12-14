use crate::{
  serverfns::auth::{PENDING_APPLICATION, PENDING_VERIFY_EMAIL, SIGNUP_PENDING_PARAM},
  ui::components::{oauth::oauth_providers::OauthProviders, signup::signup_form::SignupForm},
};
use leptos::{either::Either, prelude::*};
use leptos_fluent::move_tr;
use leptos_router::hooks::use_query_map;

#[component]
pub fn SignupPage() -> impl IntoView {
  let query = use_query_map();
  let pending = move || query.read().get(SIGNUP_PENDING_PARAM);

  view! {
    <main class="mx-auto max-w-(--breakpoint-md) p-3">
      <h1 class="text-4xl font-bold mb-4">{move_tr!("signup")}</h1>
      {move || match pending().as_deref() {
        Some(PENDING_VERIFY_EMAIL) => {
          Either::Left(view! { <p role="status">{move_tr!("signup-verify-email")}</p> })
        }
        Some(PENDING_APPLICATION) => {
          Either::Left(view! { <p role="status">{move_tr!("signup-application-sent")}</p> })
        }
        _ => {
          Either::Right(
            view! {
              <OauthProviders />
              <SignupForm />
            },
          )
        }
      }}
    </main>
  }
}
