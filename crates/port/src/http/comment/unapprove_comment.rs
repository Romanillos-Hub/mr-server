//! `POST /comments/{id}/unapprove`: hide it again.
use app::{command::UnapproveComment, io::CommentView};
use axum::extract::{Path, State, rejection::PathRejection};
use common::{auth::AuthActor, error::ApiError, jsonapi::Document};
use domain::comment::CommentId;

use super::comment_resource::{CommentResource, comment_resource};
use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    id: Result<Path<CommentId>, PathRejection>,
) -> Result<Document<CommentResource>, ApiError> {
    let Path(comment_id) = id.map_err(ApiError::invalid_request)?;
    let cmd = UnapproveComment { comment_id, actor };
    let comment = state.app.command.unapprove_comment.handle(cmd).await?;
    Ok(Document::new(comment_resource(CommentView::from(&comment))))
}
