use crate::{
  serverfns::{communities::list_communities, posts::create_create_post_action},
  ui::components::common::{signed_in::SignedIn, text_input::TextInput},
};
use lemmy_client::lemmy_api_common::community::ListCommunities;
use leptos::{form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};
use leptos_router::{components::A, hooks::use_query_map};

/// Creating a post as a plain HTML form: it works the same with or without JavaScript.
#[component]
pub fn CreatePostPage() -> impl IntoView {
  let query = use_query_map();
  // `/create_post?community_id=2` comes in with that community chosen.
  let chosen_community = move || query.read().get("community_id");

  let create_post = create_create_post_action();
  let create_post_error = move || {
    create_post.value().get().and_then(|result| {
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

  let communities = Resource::new_blocking(
    || ListCommunities {
      limit: Some(50),
      ..Default::default()
    },
    list_communities,
  );

  view! {
    <main class="mx-auto max-w-(--breakpoint-md) p-3">
      <h1 class="text-4xl font-bold mb-4">{move_tr!("create-post")}</h1>
      <SignedIn fallback=|| view! { <A href="/login">{move_tr!("login-to-post")}</A> }>
        <Transition fallback=move || {
          move_tr!("loading")
        }>
          {move || Suspend::new(async move {
            let communities = communities.await;
            let chosen = chosen_community();
            view! {
              <ActionForm attr:class="space-y-3" action=create_post>
                {create_post_error}
                <label class="block mt-4" for="post-community">
                  <span class="block mb-1">{move_tr!("community")}</span>
                  <select
                    id="post-community"
                    name="community_id"
                    class="select select-bordered w-full"
                    required
                  >
                    {communities
                      .map(|response| {
                        response
                          .items
                          .into_iter()
                          .map(|view| {
                            let id = view.community.id.0.to_string();
                            let selected = chosen.as_deref() == Some(id.as_str());
                            let label = view.community.title.clone().unwrap_or(view.community.name);
                            view! {
                              <option value=id selected=selected>
                                {label}
                              </option>
                            }
                          })
                          .collect_view()
                      })
                      .unwrap_or_default()}
                  </select>
                </label>
                <TextInput id="post-title" name="name" label=move || tr!("title") required=true />
                <TextInput
                  id="post-url"
                  name="url"
                  autocomplete="url"
                  label=move || tr!("url-optional")
                />
                <TextInput
                  id="post-alt-text"
                  name="alt_text"
                  label=move || tr!("alt-text-optional")
                />
                <label class="block mt-8" for="post-body">
                  <span class="block mb-1">{move_tr!("body-optional")}</span>
                  <textarea
                    id="post-body"
                    name="body"
                    class="textarea textarea-bordered w-full"
                    rows="8"
                  ></textarea>
                </label>
                <label class="flex items-center gap-2 mt-4">
                  <input type="checkbox" name="nsfw" class="checkbox" />
                  {move_tr!("nsfw")}
                </label>
                <div aria-hidden="true" class="hidden">
                  <input type="text" name="honeypot" tabindex="-1" autocomplete="off" />
                </div>
                <button class="btn btn-lg" type="submit">
                  {move_tr!("create")}
                </button>
              </ActionForm>
            }
          })}
        </Transition>
      </SignedIn>
    </main>
  }
}
