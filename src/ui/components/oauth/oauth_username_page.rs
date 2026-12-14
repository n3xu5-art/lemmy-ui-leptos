use crate::{
  contexts::site_resource_context::SiteResource,
  serverfns::auth::{OauthError, OauthStartNewAccount, OAUTH_ERROR_PARAM, OAUTH_MAX_ANSWER_CHARS},
  ui::components::common::text_input::TextInput,
};
use lemmy_db_schema_file::enums::RegistrationMode;
use leptos::{form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};
use leptos_router::hooks::use_query_map;

/// A first sign-in with a provider creates an account, which needs a username (and, on some
/// instances, an application answer). Submitting goes through the provider once more.
#[component]
pub fn OauthUsernamePage() -> impl IntoView {
  let site_resource = expect_context::<SiteResource>();
  let query = use_query_map();
  let provider_id = move || query.read().get("provider_id").unwrap_or_default();
  let username_error = move || {
    query.read().get(OAUTH_ERROR_PARAM).map(|reason| {
      let message = match OauthError::from_param(&reason) {
        OauthError::UsernameTaken => tr!("oauth-username-taken"),
        OauthError::AnswerTooLong => {
          tr!("oauth-answer-too-long", { "max" => OAUTH_MAX_ANSWER_CHARS })
        }
        _ => tr!("oauth-username-invalid"),
      };
      view! {
        <div class="text-error" role="alert">
          {message}
        </div>
      }
    })
  };
  let start = ServerAction::<OauthStartNewAccount>::new();
  let start_error = move || {
    start.value().get().and_then(|result| {
      result
        .map_err(|e| {
          view! {
            <div class="text-error" role="alert">
              {e.to_string()}
            </div>
          }
        })
        .err()
    })
  };

  view! {
    <main class="mx-auto max-w-(--breakpoint-md) p-3">
      <h1 class="text-4xl font-bold mb-4">{move_tr!("oauth-choose-username")}</h1>
      <p>{move_tr!("oauth-choose-username-why")}</p>
      <Transition fallback=move || {
        move_tr!("loading")
      }>
        {move || Suspend::new(async move {
          let question = site_resource
            .await
            .ok()
            .map(|site| site.site.site_view.local_site)
            .filter(|local_site| {
              local_site.registration_mode == RegistrationMode::RequireApplication
            })
            .map(|local_site| local_site.application_question.unwrap_or_default());
          view! {
            <ActionForm action=start attr:class="space-y-3">
              {start_error}
              {username_error}
              <input type="hidden" name="provider_id" value=provider_id />
              <TextInput
                id="oauth-username"
                name="username"
                label=move || tr!("username")
                required=true
                min_length=3
                autocomplete="username"
              />
              {question
                .map(|question| {
                  view! {
                    <label class="block mt-8" for="oauth-answer">
                      <span class="block mb-1">{question}</span>
                      <textarea
                        id="oauth-answer"
                        name="answer"
                        class="textarea textarea-bordered w-full"
                        rows="4"
                        maxlength=OAUTH_MAX_ANSWER_CHARS
                        required
                      ></textarea>
                    </label>
                  }
                })}
              <button class="btn btn-lg" type="submit">
                {move_tr!("oauth-continue")}
              </button>
            </ActionForm>
          }
        })}
      </Transition>
    </main>
  }
}
