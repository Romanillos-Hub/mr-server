//! `GET /link`: the list of links in the API this server replaced.
use axum::response::Response;

use super::redirect;

pub(super) async fn handle() -> Response {
    redirect("/api/links")
}
