//! `DELETE /comments/{id}`: delete a comment.
use app::command::DeleteComment;
use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use common::{auth::AuthActor, error::ApiError};
use domain::comment::CommentId;

use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    id: Result<Path<CommentId>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(comment_id) = id.map_err(ApiError::invalid_request)?;
    let cmd = DeleteComment { comment_id, actor };
    state.app.command.delete_comment.handle(cmd).await?;
    Ok(StatusCode::NO_CONTENT)
}
