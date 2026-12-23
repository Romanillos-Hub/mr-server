//! `GET /comments`: the comments the caller may see, a page at a time.
use app::query::ListComments;
use axum::extract::State;
use common::{
    auth::AuthViewer,
    error::ApiError,
    jsonapi::{Document, Parameters},
};

use super::comment_resource::{CommentResource, comment_resource};
use crate::http::{
    HttpState,
    link::OLDEST_FIRST,
    video::{VideoResource, video_resource},
};

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthViewer(viewer): AuthViewer,
    parameters: Parameters,
) -> Result<Document<Vec<CommentResource>, VideoResource>, ApiError> {
    let query = ListComments {
        viewer,
        state: parameters.filter("state")?,
        video: parameters.filter("video")?,
        page: parameters.sorted_page(OLDEST_FIRST)?,
        with_videos: parameters.include(&["video"])?.has("video"),
    };
    let found = state.app.query.list_comments.handle(query).await?;
    let included = found
        .videos
        .map(|videos| videos.into_iter().map(video_resource).collect());
    Ok(parameters
        .document(found.page, comment_resource)
        .with_included(included))
}
