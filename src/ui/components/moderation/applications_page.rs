use crate::{
  serverfns::moderation::{
    is_not_allowed,
    list_registration_applications,
    ApproveRegistrationApplication,
  },
  ui::components::moderation::{Pager, TimeAgo},
};
use lemmy_client::lemmy_api_common::{
  site::administration::ListRegistrationApplications,
  PaginationCursor,
};
use leptos::{either::EitherOf4, form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};
use leptos_router::hooks::use_query_map;

/// Registration applications for admins: read the answer, approve, or deny with a reason.
#[component]
pub fn ApplicationsPage() -> impl IntoView {
  let query = use_query_map();
  let show_all = move || query.read().get("all").is_some();
  let cursor = move || query.read().get("cursor").map(PaginationCursor);
  let decide = ServerAction::<ApproveRegistrationApplication>::new();
  let decide_error = move || {
    decide.value().get().and_then(Result::err).map(|error| {
      view! {
        <div class="text-error mb-3" role="alert">
          {error.to_string()}
        </div>
      }
    })
  };

  let applications = Resource::new_blocking(
    move || {
      (
        ListRegistrationApplications {
          unread_only: Some(!show_all()),
          page_cursor: cursor(),
          limit: Some(20),
        },
        decide.version().get(),
      )
    },
    |(body, _)| list_registration_applications(body),
  );

  view! {
    <main class="mx-auto max-w-(--breakpoint-lg) p-3">
      <h1 class="text-4xl font-bold mb-2">{move_tr!("registration-applications")}</h1>
      <p class="mb-4">
        {move || {
          if show_all() {
            view! {
              <a href="/registration_applications">{move_tr!("applications-waiting-only")}</a>
            }
              .into_any()
          } else {
            view! {
              <a href="/registration_applications?all=true">{move_tr!("applications-all")}</a>
            }
              .into_any()
          }
        }}
      </p>
      {decide_error}
      <Transition fallback=move || {
        move_tr!("loading")
      }>
        {move || Suspend::new(async move {
          match applications.await {
            Err(error) if is_not_allowed(&error) => {
              EitherOf4::A(view! { <p role="alert">{move_tr!("applications-not-allowed")}</p> })
            }
            Err(_) => {
              EitherOf4::D(view! { <p role="alert">{move_tr!("applications-could-not-load")}</p> })
            }
            Ok(page) if page.items.is_empty() => {
              EitherOf4::B(view! { <p>{move_tr!("applications-none")}</p> })
            }
            Ok(page) => {
              EitherOf4::C(
                view! {
                  <ul class="space-y-4">
                    {page
                      .items
                      .into_iter()
                      .map(|view| {
                        let application = view.registration_application;
                        let decided = view.admin.as_ref().map(|admin| admin.name.clone());
                        let approved = view.creator_local_user.accepted_application;
                        view! {
                          <li class="card bg-base-200 p-4">
                            <div class="flex flex-wrap gap-x-3 text-sm">
                              <strong>{view.creator.name}</strong>
                              <TimeAgo at=application.published_at />
                              {decided
                                .map(|admin| {
                                  let status = if approved {
                                    tr!("applications-approved-by", { "admin" => admin })
                                  } else {
                                    tr!("applications-denied-by", { "admin" => admin })
                                  };
                                  view! { <span class="badge">{status}</span> }
                                })}
                            </div>
                            <blockquote class="mt-2 whitespace-pre-wrap">
                              {application.answer}
                            </blockquote>
                            {application
                              .deny_reason
                              .map(|reason| {
                                view! {
                                  <p class="mt-1 text-sm">
                                    {move_tr!("applications-deny-reason")} ": " {reason}
                                  </p>
                                }
                              })}
                            <div class="mt-3 flex flex-wrap gap-4 items-start">
                              <ActionForm action=decide>
                                <input type="hidden" name="id" value=application.id.0 />
                                <input type="hidden" name="approve" value="true" />
                                <button class="btn btn-sm btn-success" type="submit">
                                  {move_tr!("approve")}
                                </button>
                              </ActionForm>
                              <details>
                                <summary class="btn btn-sm">{move_tr!("deny")}</summary>
                                <ActionForm action=decide attr:class="mt-2 flex gap-2 items-end">
                                  <input type="hidden" name="id" value=application.id.0 />
                                  <input type="hidden" name="approve" value="false" />
                                  <input
                                    class="input input-sm input-bordered"
                                    name="deny_reason"
                                    placeholder=tr!("reason")
                                  />
                                  <button class="btn btn-sm btn-error" type="submit">
                                    {move_tr!("confirm")}
                                  </button>
                                </ActionForm>
                              </details>
                            </div>
                          </li>
                        }
                      })
                      .collect_view()}
                  </ul>
                  <Pager
                    prev=page.prev_page
                    next=page.next_page
                    base="/registration_applications"
                    keep=if show_all() { "all=true" } else { "" }
                  />
                },
              )
            }
          }
        })}
      </Transition>
    </main>
  }
}
