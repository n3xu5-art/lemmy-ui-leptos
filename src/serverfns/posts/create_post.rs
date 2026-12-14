use lemmy_client::lemmy_api_common::community::CommunityId;
use leptos::prelude::*;

/// Creates a post. Works as a plain HTML form; on success it goes to the new post.
#[server(prefix = "/serverfn")]
pub async fn create_post(
  community_id: CommunityId,
  name: String,
  url: Option<String>,
  body: Option<String>,
  alt_text: Option<String>,
  // A checkbox is only sent when ticked.
  nsfw: Option<String>,
  honeypot: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::post::actions::CreatePost;
  use leptos::server_fn::error::NoCustomError;
  use leptos_actix::redirect;

  let filled = |value: Option<String>| value.filter(|value| !value.trim().is_empty());

  let (client, _) = get_client_and_session().await?;
  let response = client
    .create_post(CreatePost {
      name,
      community_id,
      url: filled(url),
      body: filled(body),
      alt_text: filled(alt_text),
      nsfw: Some(nsfw.is_some()),
      honeypot: filled(honeypot),
      ..Default::default()
    })
    .await
    .map_err(|e| ServerFnError::<NoCustomError>::ServerError(e.to_string()))?;

  redirect(&format!("/post/{}", response.post_view.post.id.0));
  Ok(())
}

pub fn create_create_post_action() -> ServerAction<CreatePost> {
  ServerAction::new()
}
