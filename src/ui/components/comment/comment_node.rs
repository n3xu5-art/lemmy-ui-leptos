use crate::{
  ui::components::{
    comment::reply_form::ReplyForm,
    common::{
      creator_listing::CreatorListing,
      markdown_content::MarkdownContent,
      signed_in::SignedIn,
    },
  },
  utils::get_time_since,
};
use lemmy_client::lemmy_api_common::comment::CommentView;
use leptos::prelude::*;
use leptos_fluent::move_tr;

#[component]
pub fn CommentNode(comment_view: CommentView) -> impl IntoView {
  let comment = comment_view.comment;
  let time_since = get_time_since(&comment.published_at);
  // Deleted and removed comments keep their place, so replies stay under them.
  let content = (!comment.deleted && !comment.removed).then_some(comment.content);

  view! {
    <article id=format!("comment-{}", comment.id.0) class="text-sm">
      <div class="flex flex-wrap items-center gap-x-2 text-xs">
        <CreatorListing creator=comment_view.creator />
        <span>{time_since}</span>
        <span>{move_tr!("points", { "score" => comment.score })}</span>
      </div>
      {match content {
        Some(content) => view! { <MarkdownContent content=content /> }.into_any(),
        None => view! { <p class="italic">{move_tr!("comment-gone")}</p> }.into_any(),
      }}
      <SignedIn>
        // `details` opens and closes without JavaScript.
        <details class="mt-1">
          <summary class="cursor-pointer text-xs">{move_tr!("reply")}</summary>
          <ReplyForm post_id=comment.post_id parent_id=comment.id />
        </details>
      </SignedIn>
    </article>
  }
}
