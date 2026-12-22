//! `GET /links/{id}`: one link. Anyone may read it.
use app::query::GetLink;
use axum::extract::{Path, State, rejection::PathRejection};
use common::{error::ApiError, jsonapi::Document};
use domain::link::LinkId;

use super::link_resource::{LinkResource, link_resource};
use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    id: Result<Path<LinkId>, PathRejection>,
) -> Result<Document<LinkResource>, ApiError> {
    let Path(link_id) = id.map_err(ApiError::invalid_request)?;
    let link = state.app.query.get_link.handle(GetLink { link_id }).await?;
    Ok(Document::new(link_resource(link)))
}
