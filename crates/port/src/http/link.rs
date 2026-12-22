//! HTTP port for `api/openapi/link.yaml`: see `video.rs`. Anyone reads; the
//! repository refuses the writes of whoever is not an admin.
mod add_link;
mod delete_link;
mod edit_link;
mod get_link;
mod link_content;
mod link_resource;
mod list_links;

use app::query::CreationSort;
use axum::{Router, routing::get};
use common::paginate::Sort;

pub(super) use link_content::{LinkContentAttributes, SentLinkContent};

use super::HttpState;

/// The order of the lists of videos, links and comments, unless asked
/// otherwise.
pub(super) const OLDEST_FIRST: Sort<CreationSort> = Sort {
    field: CreationSort::CreatedAt,
    descending: false,
};

pub fn router() -> Router<HttpState> {
    Router::new()
        .route("/links", get(list_links::handle).post(add_link::handle))
        .route(
            "/links/{id}",
            get(get_link::handle)
                .patch(edit_link::handle)
                .delete(delete_link::handle),
        )
}
