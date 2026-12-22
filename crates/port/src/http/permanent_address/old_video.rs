//! `GET /video/{text}`: one video in the API this server replaced, by the id it
//! had there or by its QR code.
use std::sync::Arc;

use app::{Application, query::FollowOldVideoAddress};
use axum::{
    extract::{Path, State, rejection::PathRejection},
    response::Response,
};
use common::error::ApiError;
use domain::video::VideoError;

use super::redirect;

pub(super) async fn handle(
    State(app): State<Arc<Application>>,
    text: Result<Path<String>, PathRejection>,
) -> Result<Response, ApiError> {
    let Path(text) = text.map_err(|_| VideoError::NotFound)?;
    let query = FollowOldVideoAddress { text };
    let id = app.query.follow_old_video_address.handle(query).await?;
    Ok(redirect(&format!("/api/videos/{id}")))
}
