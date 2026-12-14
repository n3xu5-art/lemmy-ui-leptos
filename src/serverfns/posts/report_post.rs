use lemmy_client::lemmy_api_common::{post::PostId, report::PostReportResponse};
use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn report_post(id: PostId, reason: String) -> Result<PostReportResponse, ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::report::CreatePostReport;
  let (client, _) = get_client_and_session().await?;

  client
    .report_post(CreatePostReport {
      post_id: id,
      reason,
      violates_instance_rules: None,
    })
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

pub fn create_report_post_action() -> ServerAction<ReportPost> {
  ServerAction::new()
}
