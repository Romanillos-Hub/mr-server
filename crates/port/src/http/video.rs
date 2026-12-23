//! HTTP port for `api/openapi/video.yaml` (nested under `/api` by the
//! service): the routes, and one file per operation. Handlers translate, call
//! the application, translate back. A wire type used by one operation lives
//! in its file; one shared by several gets its own (`video_resource`).
//! Anyone reads; the repository refuses the writes of whoever is not an admin.
mod add_video;
mod delete_video;
mod edit_video;
mod get_video;
mod list_videos;
mod sent_video;
mod video_resource;

use axum::{Router, routing::get};
use common::error::ApiError;
use domain::video::VideoError;

pub(super) use video_resource::{VIDEOS, VideoResource, video_resource};

use super::HttpState;

pub fn router() -> Router<HttpState> {
    Router::new()
        .route("/videos", get(list_videos::handle).post(add_video::handle))
        .route(
            "/videos/{id}",
            get(get_video::handle)
                .patch(edit_video::handle)
                .delete(delete_video::handle),
        )
}

/// The refusals about one value of the body that adding and editing share.
fn located(e: VideoError) -> ApiError {
    let at = match e {
        VideoError::QrCodeTaken => "/data/attributes/qrCode",
        VideoError::AlreadyExists => "/data/id",
        e => return e.into(),
    };
    ApiError::from(e).at(at)
}
