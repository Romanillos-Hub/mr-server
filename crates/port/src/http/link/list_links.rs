//! `GET /links`: every link, a page at a time. Anyone may read them.
use app::query::ListLinks;
use axum::extract::State;
use common::{
    error::ApiError,
    jsonapi::{Document, Parameters},
};

use super::link_resource::{LinkResource, link_resource};
use crate::http::{HttpState, link::OLDEST_FIRST};

pub(super) async fn handle(
    State(state): State<HttpState>,
    parameters: Parameters,
) -> Result<Document<Vec<LinkResource>>, ApiError> {
    let page = parameters.sorted_page(OLDEST_FIRST)?;
    let links = state
        .app
        .query
        .list_links
        .handle(ListLinks { page })
        .await?;
    Ok(parameters.document(links, link_resource))
}
