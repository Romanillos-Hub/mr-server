//! `GET /comments/{id}`: one comment, if the caller may see it.
use app::query::GetComment;
use axum::extract::{Path, State, rejection::PathRejection};
use common::{auth::AuthViewer, error::ApiError, jsonapi::Document};
use domain::comment::CommentId;

use super::comment_resource::{CommentResource, comment_resource};
use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthViewer(viewer): AuthViewer,
    id: Result<Path<CommentId>, PathRejection>,
) -> Result<Document<CommentResource>, ApiError> {
    let Path(comment_id) = id.map_err(ApiError::invalid_request)?;
    let query = GetComment { comment_id, viewer };
    let comment = state.app.query.get_comment.handle(query).await?;
    Ok(Document::new(comment_resource(comment)))
}
