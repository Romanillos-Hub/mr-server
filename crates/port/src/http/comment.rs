//! HTTP port for `api/openapi/comment.yaml`: see `video.rs`. The example of a
//! resource that people without an account read (`AuthViewer`) and write
//! (`public_writes`).
mod approve_comment;
mod comment_resource;
mod delete_comment;
mod get_comment;
mod list_comments;
mod send_comment;
mod unapprove_comment;

use axum::{
    Router,
    routing::{get, post},
};

use super::HttpState;

/// Sending one: under the strict limit of `http::public_writes`.
pub fn public_writes() -> Router<HttpState> {
    Router::new().route("/comments", post(send_comment::handle))
}

pub fn router() -> Router<HttpState> {
    Router::new()
        .route("/comments", get(list_comments::handle))
        .route(
            "/comments/{id}",
            get(get_comment::handle).delete(delete_comment::handle),
        )
        .route("/comments/{id}/approve", post(approve_comment::handle))
        .route("/comments/{id}/unapprove", post(unapprove_comment::handle))
}
