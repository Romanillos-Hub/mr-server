//! `GET /videos`: every video, a page at a time. Anyone may read them.
use app::query::ListVideos;
use axum::extract::State;
use common::{
    error::ApiError,
    jsonapi::{Document, Parameters},
};

use super::video_resource::{VideoResource, video_resource};
use crate::http::{HttpState, link::OLDEST_FIRST};

pub(super) async fn handle(
    State(state): State<HttpState>,
    parameters: Parameters,
) -> Result<Document<Vec<VideoResource>>, ApiError> {
    let page = parameters.sorted_page(OLDEST_FIRST)?;
    let videos = state
        .app
        .query
        .list_videos
        .handle(ListVideos { page })
        .await?;
    Ok(parameters.document(videos, video_resource))
}
