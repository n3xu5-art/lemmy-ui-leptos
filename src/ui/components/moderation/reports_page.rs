use crate::{
  serverfns::moderation::{is_not_allowed, list_reports, moderation_actions, ModerationActions},
  ui::components::moderation::{action_errors, BanForm, Pager, TimeAgo},
};
use chrono::{DateTime, Utc};
use lemmy_client::lemmy_api_common::{
  report::{
    CommentReportView,
    CommunityReportView,
    ListReports,
    PostReportView,
    PrivateMessageReportView,
    ReportCombinedView,
  },
  PaginationCursor,
};
use leptos::{either::EitherOf4, form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};
use leptos_router::hooks::use_query_map;

/// The reports queue for moderators and admins: open reports first, each with what can be done
/// about it. Everything is a plain form; Lemmy decides who may act on which report.
#[component]
pub fn ReportsPage() -> impl IntoView {
  let query = use_query_map();
  let show_resolved = move || query.read().get("all").is_some();
  let cursor = move || query.read().get("cursor").map(PaginationCursor);

  let actions = moderation_actions();
  provide_context(actions);
  let version = move || {
    actions.resolve_post_report.version().get()
      + actions.resolve_comment_report.version().get()
      + actions.resolve_private_message_report.version().get()
      + actions.remove_post.version().get()
      + actions.remove_comment.version().get()
      + actions.ban_from_community.version().get()
  };

  let reports = Resource::new_blocking(
    move || {
      (
        ListReports {
          unresolved_only: Some(!show_resolved()),
          page_cursor: cursor(),
          limit: Some(20),
          ..Default::default()
        },
        version(),
      )
    },
    |(body, _)| list_reports(body),
  );

  view! {
    <main class="mx-auto max-w-(--breakpoint-lg) p-3">
      <h1 class="text-4xl font-bold mb-2">{move_tr!("reports")}</h1>
      <p class="mb-4">
        {move || {
          if show_resolved() {
            view! { <a href="/reports">{move_tr!("reports-open-only")}</a> }.into_any()
          } else {
            view! { <a href="/reports?all=true">{move_tr!("reports-include-resolved")}</a> }
              .into_any()
          }
        }}
      </p>
      {move || action_errors(actions)}
      <Transition fallback=move || {
        move_tr!("loading")
      }>
        {move || Suspend::new(async move {
          match reports.await {
            Err(error) if is_not_allowed(&error) => {
              EitherOf4::A(view! { <p role="alert">{move_tr!("reports-not-allowed")}</p> })
            }
            Err(_) => {
              EitherOf4::D(view! { <p role="alert">{move_tr!("reports-could-not-load")}</p> })
            }
            Ok(page) if page.items.is_empty() => {
              EitherOf4::B(view! { <p>{move_tr!("reports-none")}</p> })
            }
            Ok(page) => {
              EitherOf4::C(
                view! {
                  <ul class="space-y-4">
                    {page
                      .items
                      .into_iter()
                      .map(|report| {
                        view! { <li class="card bg-base-200 p-4">{report_view(report)}</li> }
                      })
                      .collect_view()}
                  </ul>
                  <Pager
                    prev=page.prev_page
                    next=page.next_page
                    base="/reports"
                    keep=if show_resolved() { "all=true" } else { "" }
                  />
                },
              )
            }
          }
        })}
      </Transition>
    </main>
  }
}

fn report_view(report: ReportCombinedView) -> AnyView {
  match report {
    ReportCombinedView::Post(view) => view! { <PostReport view=view /> }.into_any(),
    ReportCombinedView::Comment(view) => view! { <CommentReport view=view /> }.into_any(),
    ReportCombinedView::PrivateMessage(view) => {
      view! { <PrivateMessageReport view=view /> }.into_any()
    }
    ReportCombinedView::Community(view) => view! { <CommunityReport view=view /> }.into_any(),
  }
}

#[component]
fn ReportHeader(
  kind: Signal<String>,
  reason: String,
  reporter: String,
  #[prop(into)] community: Option<String>,
  published: DateTime<Utc>,
  resolved: bool,
) -> impl IntoView {
  view! {
    <div class="flex flex-wrap gap-x-3 text-sm">
      <span class="badge">{kind}</span>
      {community
        .map(|community| {
          view! { <span>{move_tr!("reports-in", { "community" => community.clone() })}</span> }
        })}
      <span>{move_tr!("reports-by", { "reporter" => reporter.clone() })}</span>
      <TimeAgo at=published />
      {resolved
        .then(|| view! { <span class="badge badge-success">{move_tr!("reports-resolved")}</span> })}
    </div>
    <p class="mt-2">
      <strong>{move_tr!("reason")}": "</strong>
      {reason}
    </p>
  }
}

#[component]
fn PostReport(view: PostReportView) -> impl IntoView {
  let actions = expect_context::<ModerationActions>();
  let report = view.post_report;
  let post = view.post;

  view! {
    <ReportHeader
      kind=move_tr!("post")
      reason=report.reason
      reporter=view.creator.name
      community=view.community.name
      published=report.published_at
      resolved=report.resolved
    />
    <BanStatus
      banned=view.creator_banned_from_community
      until=view.creator_community_ban_expires_at
    />
    <p class="mt-2">
      <a class="link" href=format!("/post/{}", post.id.0)>
        {report.original_post_name}
      </a>
      {post
        .removed
        .then(|| {
          view! {
            " "
            <span class="badge badge-error">{move_tr!("removed")}</span>
          }
        })}
    </p>
    {report
      .original_post_body
      .map(|body| view! { <blockquote class="mt-1 opacity-80 line-clamp-4">{body}</blockquote> })}
    <div class="mt-3 flex flex-wrap gap-4 items-start">
      <ActionForm action=actions.resolve_post_report attr:class="flex gap-2 items-end">
        <input type="hidden" name="report_id" value=report.id.0 />
        <input type="hidden" name="resolved" value=(!report.resolved).to_string() />
        <input
          class="input input-sm input-bordered"
          name="conclusion"
          placeholder=tr!("reports-conclusion")
        />
        <button class="btn btn-sm" type="submit">
          {if report.resolved { move_tr!("reports-reopen") } else { move_tr!("reports-resolve") }}
        </button>
      </ActionForm>
      <details>
        <summary class="btn btn-sm">
          {if post.removed { move_tr!("restore-post") } else { move_tr!("remove-post") }}
        </summary>
        <ActionForm action=actions.remove_post attr:class="mt-2 flex gap-2 items-end">
          <input type="hidden" name="post_id" value=post.id.0 />
          <input type="hidden" name="removed" value=(!post.removed).to_string() />
          <input
            class="input input-sm input-bordered"
            name="reason"
            placeholder=tr!("reason")
            required
          />
          <button class="btn btn-sm btn-error" type="submit">
            {move_tr!("confirm")}
          </button>
        </ActionForm>
      </details>
      <BanForm
        community_id=view.community.id
        person_id=view.post_creator.id
        person_name=view.post_creator.name
        banned=view.creator_banned_from_community
      />
    </div>
  }
}

#[component]
fn CommentReport(view: CommentReportView) -> impl IntoView {
  let actions = expect_context::<ModerationActions>();
  let report = view.comment_report;
  let comment = view.comment;

  view! {
    <ReportHeader
      kind=move_tr!("comment")
      reason=report.reason
      reporter=view.creator.name
      community=view.community.name
      published=report.published_at
      resolved=report.resolved
    />
    <BanStatus
      banned=view.creator_banned_from_community
      until=view.creator_community_ban_expires_at
    />
    <blockquote class="mt-2 opacity-80 line-clamp-4">{report.original_comment_text}</blockquote>
    <p class="mt-1 text-sm">
      <a class="link" href=format!("/post/{}#comment-{}", view.post.id.0, comment.id.0)>
        {move_tr!("reports-in-post", { "post" => view.post.name.clone() })}
      </a>
      {comment
        .removed
        .then(|| {
          view! {
            " "
            <span class="badge badge-error">{move_tr!("removed")}</span>
          }
        })}
    </p>
    <div class="mt-3 flex flex-wrap gap-4 items-start">
      <ActionForm action=actions.resolve_comment_report attr:class="flex gap-2 items-end">
        <input type="hidden" name="report_id" value=report.id.0 />
        <input type="hidden" name="resolved" value=(!report.resolved).to_string() />
        <input
          class="input input-sm input-bordered"
          name="conclusion"
          placeholder=tr!("reports-conclusion")
        />
        <button class="btn btn-sm" type="submit">
          {if report.resolved { move_tr!("reports-reopen") } else { move_tr!("reports-resolve") }}
        </button>
      </ActionForm>
      <details>
        <summary class="btn btn-sm">
          {if comment.removed { move_tr!("restore-comment") } else { move_tr!("remove-comment") }}
        </summary>
        <ActionForm action=actions.remove_comment attr:class="mt-2 flex flex-wrap gap-2 items-end">
          <input type="hidden" name="comment_id" value=comment.id.0 />
          <input type="hidden" name="removed" value=(!comment.removed).to_string() />
          <input
            class="input input-sm input-bordered"
            name="reason"
            placeholder=tr!("reason")
            required
          />
          <label class="flex items-center gap-1 text-sm">
            <input type="checkbox" name="remove_children" class="checkbox checkbox-sm" />
            {move_tr!("remove-replies-too")}
          </label>
          <button class="btn btn-sm btn-error" type="submit">
            {move_tr!("confirm")}
          </button>
        </ActionForm>
      </details>
      <BanForm
        community_id=view.community.id
        person_id=view.comment_creator.id
        person_name=view.comment_creator.name
        banned=view.creator_banned_from_community
      />
    </div>
  }
}

/// Whether the author is banned from the community, and until when.
#[component]
fn BanStatus(banned: bool, until: Option<DateTime<Utc>>) -> impl IntoView {
  banned.then(|| {
    view! {
      <p class="mt-1 text-sm">
        <span class="badge badge-warning">
          {match until {
            Some(until) => {
              let until = until.format("%Y-%m-%d %H:%M UTC").to_string();
              move_tr!("banned-here-until", { "until" => until.clone() }).into_any()
            }
            None => move_tr!("banned-here-permanently").into_any(),
          }}
        </span>
      </p>
    }
  })
}

/// A report about a private message. Only admins see these.
#[component]
fn PrivateMessageReport(view: PrivateMessageReportView) -> impl IntoView {
  let actions = expect_context::<ModerationActions>();
  let report = view.private_message_report;
  // Private messages don't belong to a community.
  let no_community: Option<String> = None;

  view! {
    <ReportHeader
      kind=move_tr!("private-message")
      reason=report.reason
      reporter=view.creator.name
      community=no_community
      published=report.published_at
      resolved=report.resolved
    />
    <p class="mt-1 text-sm">
      {move_tr!("reports-sent-by", { "sender" => view.private_message_creator.name.clone() })}
    </p>
    <blockquote class="mt-2 opacity-80 line-clamp-4">{report.original_pm_text}</blockquote>
    <div class="mt-3 flex flex-wrap gap-4 items-start">
      <ActionForm action=actions.resolve_private_message_report attr:class="flex gap-2 items-end">
        <input type="hidden" name="report_id" value=report.id.0 />
        <input type="hidden" name="resolved" value=(!report.resolved).to_string() />
        <input
          class="input input-sm input-bordered"
          name="conclusion"
          placeholder=tr!("reports-conclusion")
        />
        <button class="btn btn-sm" type="submit">
          {if report.resolved { move_tr!("reports-reopen") } else { move_tr!("reports-resolve") }}
        </button>
      </ActionForm>
    </div>
  }
}

/// A report about a community itself. Shown, but not resolvable here yet: lemmy-client
/// 1.0.0-beta.2's `resolve_community_report` takes the wrong request type.
#[component]
fn CommunityReport(view: CommunityReportView) -> impl IntoView {
  let report = view.community_report;
  view! {
    <ReportHeader
      kind=move_tr!("community")
      reason=report.reason
      reporter=view.creator.name
      community=view.community.name
      published=report.published_at
      resolved=report.resolved
    />
    <p class="mt-1">{report.original_community_title.unwrap_or(report.original_community_name)}</p>
    <p class="mt-2 text-sm italic">{move_tr!("reports-community-not-yet")}</p>
  }
}
