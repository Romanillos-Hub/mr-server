//! `DELETE /links/{id}`: delete a link.
use app::command::DeleteLink;
use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use common::{auth::AuthActor, error::ApiError};
use domain::link::LinkId;

use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    id: Result<Path<LinkId>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(link_id) = id.map_err(ApiError::invalid_request)?;
    let cmd = DeleteLink { link_id, actor };
    state.app.command.delete_link.handle(cmd).await?;
    Ok(StatusCode::NO_CONTENT)
}
