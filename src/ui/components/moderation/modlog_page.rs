use crate::{
  serverfns::moderation::get_modlog,
  ui::components::moderation::{Pager, TimeAgo},
};
use lemmy_client::lemmy_api_common::{
  modlog::{GetModlog, ModlogView},
  PaginationCursor,
};
use lemmy_db_schema_file::enums::ModlogKind;
use leptos::{either::Either, prelude::*};
use leptos_fluent::{move_tr, tr};
use leptos_router::hooks::use_query_map;

/// What a modlog entry records. No wildcard arm: a kind added in a later Lemmy version fails to
/// compile here rather than showing up blank.
fn kind_label(kind: ModlogKind) -> String {
  match kind {
    ModlogKind::AdminAdd => tr!("modlog-admin-add"),
    ModlogKind::AdminBan => tr!("modlog-admin-ban"),
    ModlogKind::AdminAllowInstance => tr!("modlog-admin-allow-instance"),
    ModlogKind::AdminBlockInstance => tr!("modlog-admin-block-instance"),
    ModlogKind::AdminPurgeComment => tr!("modlog-admin-purge-comment"),
    ModlogKind::AdminPurgeCommunity => tr!("modlog-admin-purge-community"),
    ModlogKind::AdminPurgePerson => tr!("modlog-admin-purge-person"),
    ModlogKind::AdminPurgePost => tr!("modlog-admin-purge-post"),
    ModlogKind::ModAddToCommunity => tr!("modlog-mod-add-to-community"),
    ModlogKind::ModBanFromCommunity => tr!("modlog-mod-ban-from-community"),
    ModlogKind::AdminFeaturePostSite => tr!("modlog-admin-feature-post-site"),
    ModlogKind::ModFeaturePostCommunity => tr!("modlog-mod-feature-post-community"),
    ModlogKind::ModChangeCommunityVisibility => tr!("modlog-mod-change-community-visibility"),
    ModlogKind::ModLockPost => tr!("modlog-mod-lock-post"),
    ModlogKind::ModRemoveComment => tr!("modlog-mod-remove-comment"),
    ModlogKind::AdminRemoveCommunity => tr!("modlog-admin-remove-community"),
    ModlogKind::ModRemovePost => tr!("modlog-mod-remove-post"),
    ModlogKind::ModTransferCommunity => tr!("modlog-mod-transfer-community"),
    ModlogKind::ModLockComment => tr!("modlog-mod-lock-comment"),
    ModlogKind::ModWarnComment => tr!("modlog-mod-warn-comment"),
    ModlogKind::ModWarnPost => tr!("modlog-mod-warn-post"),
  }
}

/// The public record of moderation, newest first. Whether moderators are named is Lemmy's
/// setting; when it hides them, so does this page.
#[component]
pub fn ModlogPage() -> impl IntoView {
  let query = use_query_map();
  let cursor = move || query.read().get("cursor").map(PaginationCursor);
  let entries = Resource::new_blocking(
    move || GetModlog {
      page_cursor: cursor(),
      limit: Some(30),
      ..Default::default()
    },
    get_modlog,
  );

  // Labelled here rather than inline: leptos-fluent's unused-message check misses the first
  // `move_tr!` in this table header when it sits inside the `view!`.
  let time_header = move_tr!("modlog-time");

  view! {
    <main class="mx-auto max-w-(--breakpoint-lg) p-3">
      <h1 class="text-4xl font-bold mb-4">{move_tr!("modlog")}</h1>
      <Transition fallback=move || {
        move_tr!("loading")
      }>
        {move || Suspend::new(async move {
          match entries.await {
            Err(_) => {
              Either::Left(view! { <p role="alert">{move_tr!("modlog-could-not-load")}</p> })
            }
            Ok(page) => {
              let empty = page.items.is_empty();
              Either::Right(
                view! {
                  <table class="table table-sm">
                    <thead>
                      <tr>
                        <th scope="col">{time_header}</th>
                        <th scope="col">{move_tr!("modlog-what")}</th>
                        <th scope="col">{move_tr!("modlog-moderator")}</th>
                        <th scope="col">{move_tr!("modlog-target")}</th>
                        <th scope="col">{move_tr!("reason")}</th>
                      </tr>
                    </thead>
                    <tbody>{page.items.into_iter().map(entry).collect_view()}</tbody>
                  </table>
                  {empty.then(|| view! { <p>{move_tr!("modlog-empty")}</p> })}
                  <Pager prev=page.prev_page next=page.next_page base="/modlog" />
                },
              )
            }
          }
        })}
      </Transition>
    </main>
  }
}

fn entry(view: ModlogView) -> impl IntoView {
  let modlog = view.modlog;
  let target = view
    .target_post
    .map(|post| {
      view! {
        <a class="link" href=format!("/post/{}", post.id.0)>
          {post.name}
        </a>
      }
      .into_any()
    })
    .or_else(|| {
      view.target_comment.map(|comment| {
        view! {
          <a class="link" href=format!("/post/{}#comment-{}", comment.post_id.0, comment.id.0)>
            {move_tr!("comment")}
          </a>
        }
        .into_any()
      })
    })
    .or_else(|| view.target_person.map(|person| person.name.into_any()))
    .or_else(|| {
      view
        .target_community
        .map(|community| community.name.into_any())
    })
    .or_else(|| {
      view
        .target_instance
        .map(|instance| instance.domain.into_any())
    });

  view! {
    <tr>
      <td class="whitespace-nowrap">
        <TimeAgo at=modlog.published_at />
      </td>
      <td>
        {kind_label(modlog.kind)}
        {modlog
          .is_revert
          .then(|| {
            view! {
              " "
              <span class="badge">{move_tr!("modlog-undone")}</span>
            }
          })}
      </td>
      <td>{view.moderator.map(|person| person.name)}</td>
      <td>{target}</td>
      <td>{modlog.reason}</td>
    </tr>
  }
}
