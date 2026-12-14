use crate::{
  serverfns::{
    comments::{create_create_comment_action, list_comments},
    posts::get_post,
  },
  ui::components::{
    comment::{comment_nodes::CommentNodes, reply_form::ReplyForm},
    common::{
      sidebar::{
        sidebar_data::{CommunitySidebarData, SidebarData},
        Sidebar,
      },
      signed_in::SignedIn,
    },
    post::post_listing::PostListing,
  },
  utils::QueryParam,
};
use lemmy_client::lemmy_api_common::{
  comment::{CommentId, GetComments},
  post::{GetPost, PostId},
};
use lemmy_db_schema_file::enums::CommentSortType;
use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_router::hooks::{use_params_map, use_query_map};

/// How many levels of replies one page loads; deeper threads get a "continue thread" link
/// (see `CommentNodes`).
const COMMENT_DEPTH: i32 = 8;

#[component]
pub fn PostPage() -> impl IntoView {
  let params = use_params_map();

  let post_id = Signal::derive(move || {
    params
      .read()
      .get("id")
      .and_then(|post_id| Some(PostId(post_id.as_str().parse().ok()?)))
      .unwrap_or_default()
  });

  let query = use_query_map();
  // `?comment_sort=new` picks the order; `?thread=12` shows only comment 12 and its replies,
  // for threads deeper than one page loads.
  let comment_sort = Signal::derive(move || {
    query
      .read()
      .get("comment_sort")
      .and_then(|sort| CommentSortType::from_param(&sort))
  });
  let thread = Signal::derive(move || {
    query
      .read()
      .get("thread")
      .and_then(|id| id.parse().ok())
      .map(CommentId)
  });

  let post_resource = Resource::new_blocking(
    move || GetPost {
      id: Some(*post_id.read()),
      comment_id: None,
    },
    get_post,
  );

  // One action for every reply form on the page; see `ReplyForm`.
  let create_comment = create_create_comment_action();
  provide_context(create_comment);
  let create_comment_error = move || {
    create_comment.value().get().and_then(|result| {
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

  // Blocking, so the comments are in the HTML the server sends (no JavaScript needed).
  // Also reloads after each reply: with JavaScript the reply form doesn't reload the page.
  let list_comments_resource = Resource::new_blocking(
    move || {
      (
        GetComments {
          post_id: Some(*post_id.read()),
          parent_id: thread.get(),
          sort: comment_sort.get(),
          max_depth: Some(COMMENT_DEPTH),
          ..Default::default()
        },
        create_comment.version().get(),
      )
    },
    |(body, _)| list_comments(body),
  );

  let sort_link = move |sort: CommentSortType| {
    let mut query = query.get();
    query.replace("comment_sort", sort.to_param().to_string());
    query.to_query_string()
  };
  let sort_links = [
    (CommentSortType::Hot, move_tr!("hot")),
    (CommentSortType::Top, move_tr!("top")),
    (CommentSortType::New, move_tr!("new")),
    (CommentSortType::Old, move_tr!("old")),
  ]
  .map(|(sort, label)| {
    let current = move || comment_sort.get().unwrap_or_default() == sort;
    view! {
      <li>
        <a href=move || sort_link(sort) aria-current=move || current().then_some("true")>
          {label}
        </a>
      </li>
    }
  });

  view! {
    <div class="max-w-(--breakpoint-2xl) mx-auto flex gap-6 flex mt-4 mb-1 sm:gap-12 h-fit">
      <main class="basis-full lg:basis-13/20 xl:basis-7/10 flex flex-col mx-2.5 lg:mx-0 h-fit">
        <Transition>
          {move || Suspend::new(async move {
            post_resource
              .await
              .map(|post_response| view! { <PostListing post_view=post_response.post_view /> })
          })}
        </Transition>

        <section aria-label=move_tr!("comments") class="mt-6">
          <h2 class="text-2xl font-bold">{move_tr!("comments")}</h2>
          <nav aria-label=move_tr!("comment-sort")>
            <ul class="flex gap-3 text-sm [&_[aria-current]]:font-bold">{sort_links}</ul>
          </nav>
          {move || {
            thread
              .get()
              .map(|_| {
                view! {
                  <p class="mt-2">
                    // A plain link: `A` would mark it as the current page (same path).
                    <a href=move || {
                      format!("/post/{}", post_id.get().0)
                    }>{move_tr!("all-comments")}</a>
                  </p>
                }
              })
          }}
          {create_comment_error}
          <SignedIn>
            <ReplyForm post_id=post_id.get_untracked() />
          </SignedIn>
          <Transition fallback=move || {
            move_tr!("loading")
          }>
            {move || Suspend::new(async move {
              list_comments_resource
                .await
                .map(|comments| {
                  view! { <CommentNodes comments=comments.items /> }
                })
            })}
          </Transition>
        </section>
      </main>
      <aside class="hidden basis-7/20 xl:basis-3/10 lg:block me-8 sticky top-6 h-fit">
        <Transition>
          {move || Suspend::new(async move {
            post_resource
              .await
              .map(|post_response| {
                let data = SidebarData::Community(CommunitySidebarData {
                  community: post_response.community_view.community,
                  moderators: post_response.moderators.into_iter().map(|m| m.moderator).collect(),
                });

                view! { <Sidebar data=data /> }
              })
          })}
        </Transition>
      </aside>
    </div>
  }
}
