use crate::{
  contexts::site_resource_context::SiteResource,
  serverfns::auth::{create_register_action, get_captcha},
  ui::components::common::text_input::{InputType, TextInput},
};
use lemmy_db_schema_file::enums::RegistrationMode;
use leptos::{either::EitherOf3, form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};
use leptos_router::components::A;

/// Sign-up as a plain HTML form: it works the same with or without JavaScript.
#[component]
pub fn SignupForm() -> impl IntoView {
  let site_resource = expect_context::<SiteResource>();
  let register = create_register_action();
  // With JavaScript the form doesn't reload the page, so fetch the signed-in user again.
  Effect::new(move |_| {
    if register.value().get().is_some_and(|result| result.is_ok()) {
      site_resource.refetch();
    }
  });
  let register_error = move || {
    register.value().get().and_then(|result| {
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
    <Transition fallback=move || {
      move_tr!("loading")
    }>
      {move || Suspend::new(async move {
        site_resource
          .await
          .map(|site| {
            let local_site = site.site.site_view.local_site;
            let captcha_enabled = site.site.captcha_enabled;
            match local_site.registration_mode {
              RegistrationMode::Closed => {
                EitherOf3::A(view! { <p role="status">{move_tr!("signup-closed")}</p> })
              }
              mode => {
                let question = (mode == RegistrationMode::RequireApplication)
                  .then(|| local_site.application_question.clone().unwrap_or_default());
                let needs_invite = mode == RegistrationMode::RequireInvitation;
                let email_required = local_site.email_verification_required;
                EitherOf3::B(
                  view! {
                    <ActionForm attr:class="space-y-3" action=register>
                      {register_error}
                      <TextInput
                        id="signup-username"
                        name="username"
                        autocomplete="username"
                        label=move || tr!("username")
                        required=true
                        min_length=3
                      />
                      <TextInput
                        id="signup-email"
                        name="email"
                        input_type=InputType::Email
                        autocomplete="email"
                        label=move || {
                          if email_required { tr!("email") } else { tr!("email-optional") }
                        }
                        required=email_required
                      />
                      <TextInput
                        id="signup-password"
                        name="password"
                        autocomplete="new-password"
                        label=move || tr!("password")
                        input_type=InputType::Password
                        pattern=".{10,60}"
                        required=true
                      />
                      <TextInput
                        id="signup-password-verify"
                        name="password_verify"
                        autocomplete="new-password"
                        label=move || tr!("password-verify")
                        input_type=InputType::Password
                        pattern=".{10,60}"
                        required=true
                      />
                      {needs_invite
                        .then(|| {
                          view! {
                            <TextInput
                              id="signup-invite"
                              name="token"
                              autocomplete="off"
                              label=move || tr!("invite-code")
                              required=true
                            />
                          }
                        })}
                      {question
                        .map(|question| {
                          view! {
                            <label class="block mt-8" for="signup-answer">
                              <span class="block mb-1">{question}</span>
                              <textarea
                                id="signup-answer"
                                name="answer"
                                class="textarea textarea-bordered w-full"
                                rows="4"
                                required
                              ></textarea>
                            </label>
                          }
                        })}
                      {captcha_enabled.then(|| view! { <Captcha /> })}
                      // Bots fill in every field; people never see this one.
                      <div aria-hidden="true" class="hidden">
                        <label>
                          "Leave this empty"
                          <input type="text" name="honeypot" tabindex="-1" autocomplete="off" />
                        </label>
                      </div>
                      <button class="btn btn-lg" type="submit">
                        {move_tr!("signup")}
                      </button>
                      <p>
                        <A href="/login">{move_tr!("signup-have-account")}</A>
                      </p>
                    </ActionForm>
                  },
                )
              }
            }
          })
          .unwrap_or_else(|_| EitherOf3::C(move_tr!("could-not-load-site")))
      })}
    </Transition>
  }
}

/// The instance's captcha, as an image and as audio, with the field to answer it.
#[component]
fn Captcha() -> impl IntoView {
  let captcha = Resource::new_blocking(|| (), |_| get_captcha());

  view! {
    <Suspense fallback=move || {
      move_tr!("loading")
    }>
      {move || Suspend::new(async move {
        captcha
          .await
          .ok()
          .flatten()
          .map(|captcha| {
            view! {
              <fieldset class="mt-8 space-y-2">
                <legend>{move_tr!("captcha")}</legend>
                <img
                  src=format!("data:image/png;base64,{}", captcha.png)
                  alt=tr!("captcha-image")
                />
                <audio controls src=format!("data:audio/wav;base64,{}", captcha.wav)>
                  {move_tr!("captcha-audio")}
                </audio>
                <input type="hidden" name="captcha_uuid" value=captcha.uuid />
                <TextInput
                  id="signup-captcha"
                  name="captcha_answer"
                  autocomplete="off"
                  label=move || tr!("captcha-answer")
                  required=true
                />
              </fieldset>
            }
          })
      })}
    </Suspense>
  }
}
