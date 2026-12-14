use crate::utils::types::ServerActionFn;
use lemmy_client::lemmy_api_common::post::{PostId, PostResponse};
use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn vote_post(id: PostId, score: i16) -> Result<PostResponse, ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::post::actions::CreatePostLike;

  let (client, _) = get_client_and_session().await?;

  // The forms send a score (1, -1, or 0 to undo); Lemmy 1.0 takes up, down, or neither.
  let is_upvote = match score {
    1 => Some(true),
    -1 => Some(false),
    0 => None,
    _ => {
      return Err(ServerFnError::ServerError(format!(
        "a vote is 1, -1 or 0, not {score}"
      )))
    }
  };

  client
    .like_post(CreatePostLike {
      post_id: id,
      is_upvote,
    })
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

pub fn create_vote_post_action() -> ServerAction<VotePost> {
  ServerAction::new()
}

impl ServerActionFn for VotePost {
  type Out = PostResponse;
}
