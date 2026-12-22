//! `GET /.well-known/assetlinks.json`: how Android knows that the app and
//! this address belong together. The fingerprint is public: it is in every
//! copy of the app.
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;

pub(super) async fn handle() -> impl IntoResponse {
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        include_str!("assetlinks.json"),
    )
}
