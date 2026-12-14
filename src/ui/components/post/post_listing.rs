use crate::{
  contexts::site_resource_context::SiteResource,
  serverfns::posts::{create_hide_post_action, create_save_post_action, create_vote_post_action},
  ui::components::common::{
    community_listing::CommunityListing,
    content_actions::ContentActions,
    creator_listing::CreatorListing,
    icon::{Icon, IconSize, IconType},
    markdown_content::MarkdownContent,
    vote_buttons::VoteButtons,
  },
  utils::{
    get_time_since,
    is_image,
    types::{Hidden, PostOrCommentId},
  },
};
use components::A;
use hooks::use_matched;
use lemmy_client::lemmy_api_common::post::PostView;
use leptos::prelude::*;
use leptos_router::*;
use std::sync::Arc;
use thumbnail::Thumbnail;

mod thumbnail;

#[component]
pub fn PostListing(post_view: PostView) -> impl IntoView {
  let post_state = RwSignal::new(post_view.clone());

  // These post fields cannot change, so no need for signals
  let id = post_view.post.id;
  let ap_id = post_view.post.ap_id.to_string();
  let creator = Signal::stored(post_view.creator);
  let community = post_view.community;

  let post_body = Memo::new(move |_| post_state.read().post.body.as_deref().map(Arc::<str>::from));

  let post_url = Memo::new(move |_| {
    post_state
      .read()
      .post
      .url
      .as_deref()
      .map(AsRef::as_ref)
      .map(Arc::<str>::from)
  });

  let image_url = Memo::new(move |_| {
    post_state
      .read()
      .post
      .thumbnail_url
      .as_deref()
      .map(AsRef::as_ref)
      .map(Arc::from)
      .or_else(|| post_url.get().filter(|url| is_image(url.as_ref()))) // Fall back to post url if no thumbnail, but only if it is an image url
  });

  let embed_video_url = Memo::new(move |_| {
    post_state
      .read()
      .post
      .embed_video_url
      .as_ref()
      .map(ToString::to_string)
  });
  let has_embed_video_url = Signal::derive(move || embed_video_url.read().is_some());

  let time_since_post = Memo::new(move |_| get_time_since(&post_state.read().post.published_at));
  let site_resource = expect_context::<SiteResource>();

  // TODO: These fields will need to be updateable once editing posts is supported
  let (post_name, _set_post_name) = slice!(post_state.post.name);

  // TODO: Will need setter once creating comments is supported
  let comments = Signal::derive(move || post_state.read().post.comments);
  let num_comments_label = Signal::derive(move || format!("{} comments", comments.get()));

  // Lemmy 1.0 keeps the signed-in user's state for a post in `post_actions`, and the counts on
  // the post itself. The vote buttons still speak in scores: 1 up, -1 down.
  let my_vote = Signal::derive(move || {
    post_state
      .read()
      .post_actions
      .as_ref()
      .and_then(|actions| actions.vote_is_upvote)
      .map(|is_upvote| if is_upvote { 1 } else { -1 })
  });
  let score = Signal::derive(move || i64::from(post_state.read().post.score));

  // Vote and save answer with the whole updated post, so take it as the new state.
  let vote_action = create_vote_post_action();
  Effect::new(move |_| {
    let response = vote_action.value();

    if let Some(response) = response.read().as_ref().and_then(|r| r.as_ref().ok()) {
      post_state.set(response.post_view.clone());
    }
  });

  let saved = Signal::derive(move || {
    post_state
      .read()
      .post_actions
      .as_ref()
      .is_some_and(|actions| actions.saved_at.is_some())
  });
  let save_action = create_save_post_action();
  Effect::new(move |_| {
    let response = save_action.value();

    if let Some(response) = response.read().as_ref().and_then(|r| r.as_ref().ok()) {
      post_state.set(response.post_view.clone());
    }
  });

  // Hiding answers only with success, so the state is kept here.
  let hidden_state = RwSignal::new(Hidden(
    post_view
      .post_actions
      .as_ref()
      .is_some_and(|actions| actions.hidden_at.is_some()),
  ));
  let hidden: Signal<Hidden> = hidden_state.into();
  let hide_post_action = create_hide_post_action();
  Effect::new(move |_| {
    let response = hide_post_action.value();

    if response
      .read()
      .as_ref()
      .and_then(|r| r.as_ref().ok().map(|r| r.success))
      .unwrap_or(false)
    {
      hidden_state.update(|hidden| hidden.0 = !hidden.0);
    }
  });
  provide_context(hidden);
  provide_context(hide_post_action);

  let is_on_post_page = use_matched().read_untracked().starts_with("/post");

  view! {
    <article class="w-full h-fit pe-1">
      <div class="grid grid-areas-post-listing items-center gap-2.5">
        <VoteButtons
          id=PostOrCommentId::Post(id)
          my_vote=my_vote
          score=score
          vote_action=vote_action
          class="grid-in-vote"
        />
        <Thumbnail url=post_url image_url=image_url has_embed_url=has_embed_video_url id=id />

        <Show
          when=move || is_on_post_page
          fallback=move || {
            view! {
              <h2 class="text-lg font-medium grid-in-title">
                <A href=format!("/post/{id}")>{post_name}</A>
              </h2>
            }
          }
        >
          <h1 class="text-4xl font-bold grid-in-title">{post_name}</h1>
        </Show>
        <div class="grid-in-to">
          <div class="flex flex-wrap items-center gap-1.5">
            <CreatorListing creator=creator />
            <div class="text-sm">to</div>
            <CommunityListing community=community />
          </div>
          <div class="flex flex-wrap items-center gap-1.5 mt-2">
            <div class="text-xs badge badge-ghost gap-x-0.5">
              <Icon icon=IconType::Clock size=IconSize::Small />
              {time_since_post}
            </div>
            <Transition>
              {move || Suspend::new(async move {
                site_resource
                  .await
                  .map(|site_response| {
                    let language_id = post_state.read().post.language_id;
                    (language_id.0 != 0)
                      .then(|| {
                        site_response
                          .site
                          .all_languages
                          .into_iter()
                          .find(|l| l.id == language_id)
                          .map(|l| {
                            view! {
                              <div class="text-xs badge badge-ghost gap-x-0.5">
                                <Icon icon=IconType::Language size=IconSize::Small />
                                {l.name}
                              </div>
                            }
                          })
                      })
                  })
              })}
            </Transition>
          </div>
        </div>

        <div class="flex items-center gap-x-2 grid-in-actions">
          <A
            href=move || { format!("/post/{id}") }
            attr:class="text-sm whitespace-nowrap"
            attr:title=num_comments_label
            attr:aria-label=num_comments_label
          >
            <Icon icon=IconType::Comment class="inline align-baseline" />
            " "
            <span class="align-sub">{comments}</span>
          </A>
          <ContentActions
            post_or_comment_id=PostOrCommentId::Post(id)
            saved=saved
            save_action=save_action
            creator=creator
            ap_id=ap_id
          />
        </div>
      </div>
      {move || {
        post_body
          .read()
          .as_ref()
          .map(|body| {
            is_on_post_page.then(|| view! { <MarkdownContent content=Arc::clone(body) /> })
          })
      }}
    </article>
  }
}
