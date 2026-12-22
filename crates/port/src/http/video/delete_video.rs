//! `DELETE /videos/{id}`: delete a video.
use app::command::DeleteVideo;
use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use common::{auth::AuthActor, error::ApiError};
use domain::video::VideoId;

use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    id: Result<Path<VideoId>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(video_id) = id.map_err(ApiError::invalid_request)?;
    let cmd = DeleteVideo { video_id, actor };
    state.app.command.delete_video.handle(cmd).await?;
    Ok(StatusCode::NO_CONTENT)
}
