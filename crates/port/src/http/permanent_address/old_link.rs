//! `GET /link/{text}`: one link in the API this server replaced, by the id it
//! had there.
use std::sync::Arc;

use app::{Application, query::FollowOldLinkAddress};
use axum::{
    extract::{Path, State, rejection::PathRejection},
    response::Response,
};
use common::error::ApiError;
use domain::link::LinkError;

use super::redirect;

pub(super) async fn handle(
    State(app): State<Arc<Application>>,
    text: Result<Path<String>, PathRejection>,
) -> Result<Response, ApiError> {
    let Path(text) = text.map_err(|_| LinkError::NotFound)?;
    let query = FollowOldLinkAddress { text };
    let id = app.query.follow_old_link_address.handle(query).await?;
    Ok(redirect(&format!("/api/links/{id}")))
}
