use crate::serverfns::comments::CreateComment;
use lemmy_client::lemmy_api_common::{comment::CommentId, post::PostId};
use leptos::{form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};

/// A reply to a post, or to a comment with `parent_id`, as a plain HTML form.
///
/// All reply forms on a page share one action (from context), so an error shows once, at the
/// top of the comments, whichever form it came from.
#[component]
pub fn ReplyForm(
  post_id: PostId,
  #[prop(optional, into)] parent_id: Option<CommentId>,
) -> impl IntoView {
  let create_comment = expect_context::<ServerAction<CreateComment>>();
  let field_id = match parent_id {
    Some(parent_id) => format!("reply-to-{}", parent_id.0),
    None => String::from("reply-to-post"),
  };

  view! {
    <ActionForm action=create_comment attr:class="mt-2 space-y-2">
      <input type="hidden" name="post_id" value=post_id.0 />
      {parent_id.map(|id| view! { <input type="hidden" name="parent_id" value=id.0 /> })}
      <label class="sr-only" for=field_id.clone()>
        {move_tr!("reply")}
      </label>
      <textarea
        id=field_id
        name="content"
        class="textarea textarea-bordered w-full"
        rows="3"
        placeholder=tr!("reply-placeholder")
        required
      ></textarea>
      <button class="btn btn-sm" type="submit">
        {move_tr!("reply")}
      </button>
    </ActionForm>
  }
}
