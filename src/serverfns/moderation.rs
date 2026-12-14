//! Moderation: the reports queue, removing content, community bans, registration applications
//! and the modlog. Every action is a plain HTML form; Lemmy checks who may do what.

use lemmy_client::lemmy_api_common::{
  comment::CommentId,
  community::CommunityId,
  modlog::{GetModlog as GetModlogBody, ModlogView},
  person::{actions::moderation::RegistrationApplicationView, PersonId},
  post::PostId,
  report::{
    CommentReportId,
    ListReports as ListReportsBody,
    PostReportId,
    PrivateMessageReportId,
    ReportCombinedView,
  },
  site::administration::ListRegistrationApplications as ListRegistrationApplicationsBody,
  PagedResponse,
};
#[cfg(feature = "ssr")]
use leptos::prelude::server_fn::error::NoCustomError;
use leptos::prelude::{server, server_fn::codec::GetUrl, ServerAction, ServerFnError};

/// The error a list gives someone who isn't a moderator or admin, so a page can tell it apart
/// from "couldn't load".
pub const NOT_ALLOWED: &str = "not_allowed";

/// Whether an error from a moderation list means "not yours to see".
pub fn is_not_allowed(error: &ServerFnError) -> bool {
  matches!(error, ServerFnError::ServerError(message) if message == NOT_ALLOWED)
}

/// Lemmy's "you may not" errors become [`NOT_ALLOWED`]; anything else keeps its message.
#[cfg(feature = "ssr")]
fn list_error(e: lemmy_client::lemmy_api_common::error::LemmyErrorType) -> ServerFnError {
  use lemmy_client::lemmy_api_common::error::LemmyErrorType;
  match e {
    LemmyErrorType::NotAModOrAdmin
    | LemmyErrorType::NotAnAdmin
    | LemmyErrorType::IncorrectLogin => {
      ServerFnError::<NoCustomError>::ServerError(NOT_ALLOWED.into())
    }
    e => lemmy_error(e),
  }
}

/// A form leaves an optional field empty; Lemmy wants it left out.
#[cfg(feature = "ssr")]
fn filled(value: Option<String>) -> Option<String> {
  value.filter(|value| !value.trim().is_empty())
}

#[cfg(feature = "ssr")]
fn lemmy_error(e: impl std::fmt::Display) -> ServerFnError {
  ServerFnError::<NoCustomError>::ServerError(e.to_string())
}

/// A checkbox is only sent when ticked.
#[cfg(feature = "ssr")]
fn ticked(value: Option<String>) -> bool {
  value.is_some()
}

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn list_reports(
  body: ListReportsBody,
) -> Result<PagedResponse<ReportCombinedView>, ServerFnError> {
  use crate::utils::get_client_and_session;
  let (client, _) = get_client_and_session().await?;
  client.list_reports(body).await.map_err(list_error)
}

#[server(prefix = "/serverfn")]
pub async fn resolve_post_report(
  report_id: PostReportId,
  resolved: bool,
  conclusion: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::report::ResolvePostReport;
  let (client, _) = get_client_and_session().await?;
  client
    .resolve_post_report(ResolvePostReport {
      report_id,
      resolved,
      conclusion: filled(conclusion),
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

#[server(prefix = "/serverfn")]
pub async fn resolve_comment_report(
  report_id: CommentReportId,
  resolved: bool,
  conclusion: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::report::ResolveCommentReport;
  let (client, _) = get_client_and_session().await?;
  client
    .resolve_comment_report(ResolveCommentReport {
      report_id,
      resolved,
      conclusion: filled(conclusion),
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

#[server(prefix = "/serverfn")]
pub async fn resolve_private_message_report(
  report_id: PrivateMessageReportId,
  resolved: bool,
  conclusion: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::report::ResolvePrivateMessageReport;
  let (client, _) = get_client_and_session().await?;
  client
    .resolve_private_message_report(ResolvePrivateMessageReport {
      report_id,
      resolved,
      conclusion: filled(conclusion),
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

#[server(prefix = "/serverfn")]
pub async fn remove_post(
  post_id: PostId,
  removed: bool,
  reason: String,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::post::actions::moderation::RemovePost;
  let (client, _) = get_client_and_session().await?;
  client
    .remove_post(RemovePost {
      post_id,
      removed,
      reason,
      remove_children: None,
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

#[server(prefix = "/serverfn")]
pub async fn remove_comment(
  comment_id: CommentId,
  removed: bool,
  reason: String,
  remove_children: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::comment::actions::moderation::RemoveComment;
  let (client, _) = get_client_and_session().await?;
  client
    .remove_comment(RemoveComment {
      comment_id,
      removed,
      reason,
      // Careful: when `remove_children` is present, Lemmy applies *its* value to the whole
      // thread and ignores `removed`. So send it only when asked, and with the same value.
      remove_children: ticked(remove_children).then_some(removed),
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

/// The ban lengths offered, in days; [`BAN_PERMANENT`] is the explicit "until lifted".
pub const BAN_DAYS: [u32; 5] = [1, 3, 7, 30, 365];
pub const BAN_PERMANENT: &str = "permanent";

/// Bans someone from a community, for `days` days or until lifted (`days=permanent`).
/// Unbanning sends no `days`.
#[server(prefix = "/serverfn")]
pub async fn ban_from_community(
  community_id: CommunityId,
  person_id: PersonId,
  ban: bool,
  reason: String,
  days: Option<String>,
  remove_data: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::community::actions::moderation::BanFromCommunity;
  use std::time::{SystemTime, UNIX_EPOCH};

  // A ban's length is chosen on purpose (a number of days, or permanent); only unbanning may
  // leave it out.
  let days = match (ban, filled(days).as_deref().map(str::trim)) {
    (false, _) | (true, Some(BAN_PERMANENT)) => None,
    (true, None) => {
      return Err(ServerFnError::<NoCustomError>::ServerError(
        "choose how long the ban lasts".into(),
      ))
    }
    (true, Some(days)) => Some(
      days
        .parse::<u32>()
        .ok()
        .filter(|days| (1..=3650).contains(days))
        .ok_or_else(|| {
          ServerFnError::<NoCustomError>::ServerError(
            "a ban lasts 1 to 3650 days, or is permanent".into(),
          )
        })?,
    ),
  };
  let now = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_err(lemmy_error)?
    .as_secs();
  let expires_at = days.map(|days| (now + u64::from(days) * 86_400) as i64);

  let (client, _) = get_client_and_session().await?;
  client
    .ban_from_community(BanFromCommunity {
      community_id,
      person_id,
      ban,
      remove_or_restore_data: ticked(remove_data).then_some(true),
      reason,
      expires_at,
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn list_registration_applications(
  body: ListRegistrationApplicationsBody,
) -> Result<PagedResponse<RegistrationApplicationView>, ServerFnError> {
  use crate::utils::get_client_and_session;
  let (client, _) = get_client_and_session().await?;
  client
    .list_registration_applications(body)
    .await
    .map_err(list_error)
}

#[server(prefix = "/serverfn")]
pub async fn approve_registration_application(
  id: lemmy_client::lemmy_api_common::person::actions::moderation::RegistrationApplicationId,
  approve: bool,
  deny_reason: Option<String>,
) -> Result<(), ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::site::administration::ApproveRegistrationApplication;
  let (client, _) = get_client_and_session().await?;
  client
    .approve_registration_application(ApproveRegistrationApplication {
      id,
      approve,
      deny_reason: filled(deny_reason),
    })
    .await
    .map(|_| ())
    .map_err(lemmy_error)
}

#[server(prefix = "/serverfn", input = GetUrl)]
pub async fn get_modlog(body: GetModlogBody) -> Result<PagedResponse<ModlogView>, ServerFnError> {
  use crate::utils::get_client_and_session;
  let (client, _) = get_client_and_session().await?;
  client.get_modlog(body).await.map_err(lemmy_error)
}

/// Every moderation action on a page shares one of these per kind, so an error shows once.
pub fn moderation_actions() -> ModerationActions {
  ModerationActions {
    resolve_post_report: ServerAction::new(),
    resolve_comment_report: ServerAction::new(),
    resolve_private_message_report: ServerAction::new(),
    remove_post: ServerAction::new(),
    remove_comment: ServerAction::new(),
    ban_from_community: ServerAction::new(),
  }
}

#[derive(Clone, Copy)]
pub struct ModerationActions {
  pub resolve_post_report: ServerAction<ResolvePostReport>,
  pub resolve_comment_report: ServerAction<ResolveCommentReport>,
  pub resolve_private_message_report: ServerAction<ResolvePrivateMessageReport>,
  pub remove_post: ServerAction<RemovePost>,
  pub remove_comment: ServerAction<RemoveComment>,
  pub ban_from_community: ServerAction<BanFromCommunity>,
}
