use lemmy_client::lemmy_api_common::comment::{CommentId, CommentResponse};
use leptos::prelude::*;

#[server(prefix = "/serverfn")]
async fn report_comment(id: CommentId, reason: String) -> Result<CommentResponse, ServerFnError> {
  use crate::utils::get_client_and_session;
  use lemmy_client::lemmy_api_common::report::CreateCommentReport;
  let (client, _) = get_client_and_session().await?;

  client
    .report_comment(CreateCommentReport {
      comment_id: id,
      reason,
      violates_instance_rules: None,
    })
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

pub fn create_report_comment_action() -> ServerAction<ReportComment> {
  ServerAction::new()
}
