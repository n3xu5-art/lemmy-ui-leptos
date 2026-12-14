use lemmy_client::lemmy_api_common::{comment::CommentId, post::PostId};
use leptos::prelude::*;

/// Replies to a post, or to a comment when `parent_id` is set. Works as a plain HTML form; the
/// browser goes back to the post, which then shows the new comment.
#[server(prefix = "/serverfn")]
pub async fn create_comment(
  post_id: PostId,
  parent_id: Option<CommentId>,
  content: String,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::comment::actions::CreateComment;
  use leptos::server_fn::error::NoCustomError;

  // Lemmy 1.0 accepts an empty comment; a reply with nothing in it is a mistake.
  if content.trim().is_empty() {
    return Err(ServerFnError::<NoCustomError>::ServerError(
      "a reply can't be empty".into(),
    ));
  }

  let (client, _) = get_client_and_session().await?;
  client
    .create_comment(CreateComment {
      content,
      post_id,
      parent_id,
      language_id: None,
    })
    .await
    .map_err(|e| ServerFnError::<NoCustomError>::ServerError(e.to_string()))?;

  Ok(())
}

pub fn create_create_comment_action() -> ServerAction<CreateComment> {
  ServerAction::new()
}
