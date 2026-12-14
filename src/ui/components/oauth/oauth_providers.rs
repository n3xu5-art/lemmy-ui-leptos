use crate::{
  contexts::site_resource_context::SiteResource,
  serverfns::auth::{OauthError, OAUTH_ERROR_PARAM},
};
use leptos::prelude::*;
use leptos_fluent::{move_tr, tr};
use leptos_router::hooks::use_query_map;

/// "Sign in with …" links for the instance's providers. Plain links: the server does the rest.
#[component]
pub fn OauthProviders() -> impl IntoView {
  let site_resource = expect_context::<SiteResource>();
  let query = use_query_map();
  let error = move || {
    query.read().get(OAUTH_ERROR_PARAM).map(|reason| {
      let message = match OauthError::from_param(&reason) {
        OauthError::Expired => tr!("oauth-error-expired"),
        OauthError::Denied => tr!("oauth-error-denied"),
        OauthError::RegistrationClosed => tr!("oauth-error-registration-closed"),
        _ => tr!("oauth-error-failed"),
      };
      view! {
        <div class="text-error" role="alert">
          {message}
        </div>
      }
    })
  };

  view! {
    {error}
    <Transition>
      {move || Suspend::new(async move {
        site_resource
          .await
          .ok()
          .filter(|site| !site.site.oauth_providers.is_empty())
          .map(|site| {
            view! {
              <ul class="space-y-2 my-4" aria-label=move_tr!("oauth-providers")>
                {site
                  .site
                  .oauth_providers
                  .into_iter()
                  .map(|provider| {
                    let label = tr!(
                      "sign-in-with", { "provider" => provider.display_name.clone() }
                    );
                    view! {
                      <li>
                        // `rel="external"`: the router must not handle this link itself.
                        <a
                          class="btn btn-outline w-full"
                          rel="external"
                          href=format!("/serverfn/oauth_start?provider_id={}", provider.id.0)
                        >
                          {label}
                        </a>
                      </li>
                    }
                  })
                  .collect_view()}
              </ul>
            }
          })
      })}
    </Transition>
  }
}
