//! `GET /siempre-abierto/video/qr/{code}`: a place's panel leads to its blog
//! post, and to the blog if no video has the code.
use std::sync::Arc;

use app::{Application, query::FollowVideoQr};
use axum::{
    extract::{Path, State, rejection::PathRejection},
    response::Response,
};
use common::error::ApiError;

use super::redirect;

pub(super) async fn handle(
    State(app): State<Arc<Application>>,
    code: Result<Path<String>, PathRejection>,
) -> Result<Response, ApiError> {
    // One that cannot be read is one that no video has.
    let code = code.map_or_else(|_| String::new(), |Path(code)| code);
    let query = FollowVideoQr { code };
    Ok(redirect(&app.query.follow_video_qr.handle(query).await?))
}
