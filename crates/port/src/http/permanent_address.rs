//! Addresses outside `/api` that are printed on panels or were shared before
//! this server existed, so they never change (docs/domain.md, "Permanent
//! addresses"). They are no part of the API and in no spec: `GET` only, and
//! every one but the Android declaration is a 307 to somewhere else.
//!
//! No `jsonapi::layer` here: a link shared with `?utm_source=...` behind it
//! has to work too.
//!
//! Whoever builds the server also has to `reserve` `PREFIXES`, or the web
//! app answers the addresses that do not exist with its own page and a 200.
mod android_declaration;
mod app_qr;
mod old_link;
mod old_links;
mod old_video;
mod old_videos;
mod video_qr;

use std::sync::Arc;

use app::Application;
use axum::{
    Router,
    http::{HeaderValue, StatusCode, header::CACHE_CONTROL},
    middleware,
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use common::{error::ApiError, web::correlation_id};

/// Everything under these belongs to the server. `/videos` and `/links` are
/// here because they never existed, and have to go on not existing.
pub const PREFIXES: [&str; 6] = [
    "/siempre-abierto",
    "/.well-known",
    "/video",
    "/link",
    "/videos",
    "/links",
];

pub fn router(app: Arc<Application>) -> Router {
    Router::new()
        // The panels' addresses, and the same with a slash behind: some
        // readers and people add one, and the server before this one took it.
        .route("/siempre-abierto/video/qr/{code}", get(video_qr::handle))
        .route("/siempre-abierto/video/qr/{code}/", get(video_qr::handle))
        .route(app_qr::PATH, get(app_qr::handle))
        .route(&format!("{}/", app_qr::PATH), get(app_qr::handle))
        .route(
            "/.well-known/assetlinks.json",
            get(android_declaration::handle),
        )
        .route("/video", get(old_videos::handle))
        .route("/video/{text}", get(old_video::handle))
        .route("/link", get(old_links::handle))
        .route("/link/{text}", get(old_link::handle))
        .method_not_allowed_fallback(|| async {
            ApiError::plain(
                StatusCode::METHOD_NOT_ALLOWED,
                "method-not-allowed",
                "this path does not answer that method",
            )
        })
        .layer(middleware::from_fn(correlation_id))
        .with_state(app)
}

/// 307, and nobody keeps it: the same panel follows its video's post when it
/// changes.
fn redirect(to: &str) -> Response {
    let not_stored = [(CACHE_CONTROL, HeaderValue::from_static("no-store"))];
    (not_stored, Redirect::temporary(to)).into_response()
}
