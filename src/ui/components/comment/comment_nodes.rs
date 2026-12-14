use crate::ui::components::comment::comment_node::CommentNode;
use lemmy_client::lemmy_api_common::comment::{CommentId, CommentView};
use leptos::prelude::*;
use leptos_fluent::move_tr;
use std::collections::HashMap;

/// The parent of a comment, read from its path (`0.12.40` is comment 40, a reply to 12).
fn parent_id(path: &str) -> Option<CommentId> {
  let mut ids = path.rsplit('.').skip(1);
  ids
    .next()
    .and_then(|id| id.parse().ok())
    .filter(|id| *id != 0)
    .map(CommentId)
}

/// Comments as a nested list, replies under the comment they answer.
#[component]
pub fn CommentNodes(comments: Vec<CommentView>) -> impl IntoView {
  let ids: Vec<CommentId> = comments.iter().map(|c| c.comment.id).collect();
  let mut children: HashMap<Option<CommentId>, Vec<CommentView>> = HashMap::new();
  for comment_view in comments {
    // A reply whose parent wasn't loaded (past the depth limit) is shown at the top level.
    let parent = parent_id(&comment_view.comment.path).filter(|parent| ids.contains(parent));
    children.entry(parent).or_default().push(comment_view);
  }

  comment_list(None, &mut children)
}

fn comment_list(
  parent: Option<CommentId>,
  children: &mut HashMap<Option<CommentId>, Vec<CommentView>>,
) -> AnyView {
  let Some(comments) = children.remove(&parent) else {
    return ().into_any();
  };

  view! {
    <ul class=if parent.is_some() {
      "ms-4 border-s-2 border-base-300 ps-3"
    } else {
      ""
    }>
      {comments
        .into_iter()
        .map(|comment_view| {
          let id = comment_view.comment.id;
          let post_id = comment_view.comment.post_id;
          let has_unloaded_replies = comment_view.comment.child_count > 0
            && !children.contains_key(&Some(id));
          let replies = comment_list(Some(id), children);
          let continue_thread = has_unloaded_replies
            .then(|| {
              // Replies past the depth one page loads: a plain link to just this thread.
              view! {
                <a href=format!("/post/{}?thread={}", post_id.0, id.0) class="ms-4 text-xs link">
                  {move_tr!("continue-thread")}
                </a>
              }
            });
          view! {
            <li class="mt-3">
              <CommentNode comment_view=comment_view />
              {replies}
              {continue_thread}
            </li>
          }
        })
        .collect_view()}
    </ul>
  }
  .into_any()
}

#[cfg(test)]
mod tests {
  use super::parent_id;
  use lemmy_client::lemmy_api_common::comment::CommentId;

  #[test]
  fn parent_comes_from_the_path() {
    assert_eq!(parent_id("0.40"), None);
    assert_eq!(parent_id("0.12.40"), Some(CommentId(12)));
    assert_eq!(parent_id("0.3.12.40"), Some(CommentId(12)));
  }
}
