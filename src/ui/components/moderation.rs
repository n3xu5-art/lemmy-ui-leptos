pub mod applications_page;
pub mod modlog_page;
pub mod reports_page;

use crate::{
  serverfns::moderation::{ModerationActions, BAN_DAYS, BAN_PERMANENT},
  utils::get_time_since,
};
use chrono::{DateTime, Utc};
use lemmy_client::lemmy_api_common::{community::CommunityId, person::PersonId, PaginationCursor};
use leptos::{form::ActionForm, prelude::*};
use leptos_fluent::{move_tr, tr};

/// The latest failed moderation action on the page, if any.
pub fn action_errors(actions: ModerationActions) -> impl IntoView {
  let error = actions
    .resolve_post_report
    .value()
    .get()
    .and_then(Result::err)
    .or_else(|| {
      actions
        .resolve_comment_report
        .value()
        .get()
        .and_then(Result::err)
    })
    .or_else(|| {
      actions
        .resolve_private_message_report
        .value()
        .get()
        .and_then(Result::err)
    })
    .or_else(|| actions.remove_post.value().get().and_then(Result::err))
    .or_else(|| actions.remove_comment.value().get().and_then(Result::err))
    .or_else(|| {
      actions
        .ban_from_community
        .value()
        .get()
        .and_then(Result::err)
    });
  error.map(|error| {
    view! {
      <div class="text-error mb-3" role="alert">
        {error.to_string()}
      </div>
    }
  })
}

/// Ban (or unban) someone from a community, as a plain form behind a `details`.
#[component]
pub fn BanForm(
  community_id: CommunityId,
  person_id: PersonId,
  person_name: String,
  banned: bool,
) -> impl IntoView {
  let actions = expect_context::<ModerationActions>();
  let label = if banned {
    tr!("unban-from-community", { "person" => person_name.clone() })
  } else {
    tr!("ban-from-community", { "person" => person_name.clone() })
  };

  view! {
    <details>
      <summary class="btn btn-sm">{label}</summary>
      <ActionForm
        action=actions.ban_from_community
        attr:class="mt-2 flex flex-wrap gap-2 items-end"
      >
        <input type="hidden" name="community_id" value=community_id.0 />
        <input type="hidden" name="person_id" value=person_id.0 />
        <input type="hidden" name="ban" value=(!banned).to_string() />
        <input
          class="input input-sm input-bordered"
          name="reason"
          placeholder=tr!("reason")
          required
        />
        {(!banned)
          .then(|| {
            view! {
              <label class="flex items-center gap-1 text-sm">
                {move_tr!("ban-length")}
                <select name="days" class="select select-sm select-bordered" required>
                  {BAN_DAYS
                    .map(|days| {
                      view! {
                        <option value=days.to_string() selected=days == 7>
                          {tr!("ban-days", { "days" => days })}
                        </option>
                      }
                    })}
                  <option value=BAN_PERMANENT>{move_tr!("ban-permanent")}</option>
                </select>
              </label>
              <label class="flex items-center gap-1 text-sm">
                <input type="checkbox" name="remove_data" class="checkbox checkbox-sm" />
                {move_tr!("ban-remove-content")}
              </label>
            }
          })}
        <button class="btn btn-sm btn-error" type="submit">
          {move_tr!("confirm")}
        </button>
      </ActionForm>
    </details>
  }
}

/// "Previous" and "next" for Lemmy's cursor pagination, as plain links. `keep` is query text
/// to carry along (such as `all=true`).
#[component]
pub fn Pager(
  prev: Option<PaginationCursor>,
  next: Option<PaginationCursor>,
  base: &'static str,
  #[prop(optional)] keep: &'static str,
) -> impl IntoView {
  let link = move |cursor: PaginationCursor| {
    let mut href = format!("{base}?cursor={}", urlencode(&cursor.0));
    if !keep.is_empty() {
      href.push('&');
      href.push_str(keep);
    }
    href
  };
  let prev = prev.map(link);
  let next = next.map(link);

  (prev.is_some() || next.is_some()).then(|| {
    view! {
      <nav class="mt-4 flex gap-2" aria-label=move_tr!("pages")>
        {prev
          .map(|href| {
            view! {
              <a class="btn btn-sm" rel="prev" href=href>
                {move_tr!("previous-page")}
              </a>
            }
          })}
        {next
          .map(|href| {
            view! {
              <a class="btn btn-sm" rel="next" href=href>
                {move_tr!("next-page")}
              </a>
            }
          })}
      </nav>
    }
  })
}

/// "3 hours ago", with the exact time for anyone who needs it: in the tooltip, and as a
/// machine-readable `<time>`.
#[component]
pub fn TimeAgo(at: DateTime<Utc>) -> impl IntoView {
  let exact = at.format("%Y-%m-%d %H:%M UTC").to_string();
  view! {
    <time datetime=at.to_rfc3339() title=exact>
      {get_time_since(&at)}
    </time>
  }
}

fn urlencode(value: &str) -> String {
  value
    .bytes()
    .map(|b| match b {
      b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
        (b as char).to_string()
      }
      _ => format!("%{b:02X}"),
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn cursors_are_url_safe() {
    assert_eq!(super::urlencode("a+b/c=="), "a%2Bb%2Fc%3D%3D");
  }
}
