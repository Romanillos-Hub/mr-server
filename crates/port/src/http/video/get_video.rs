//! `GET /videos/{id}`: one video. Anyone may read it.
use app::query::GetVideo;
use axum::extract::{Path, State, rejection::PathRejection};
use common::{error::ApiError, jsonapi::Document};
use domain::video::VideoId;

use super::video_resource::{VideoResource, video_resource};
use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    id: Result<Path<VideoId>, PathRejection>,
) -> Result<Document<VideoResource>, ApiError> {
    let Path(video_id) = id.map_err(ApiError::invalid_request)?;
    let video = state
        .app
        .query
        .get_video
        .handle(GetVideo { video_id })
        .await?;
    Ok(Document::new(video_resource(video)))
}
