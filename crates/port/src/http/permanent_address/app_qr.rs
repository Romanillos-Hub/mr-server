//! `GET /siempre-abierto/app/qr/<code>`: the panel that offers the app. It
//! has one code; any other is a 404.
use axum::response::Response;

use super::redirect;

pub(super) const PATH: &str = "/siempre-abierto/app/qr/47244846-5012-4e30-9fd7-e700b5c20df5";

const GOOGLE_PLAY: &str = "https://play.google.com/store/apps/details?id=com.romanillos.pack&gl=ES";

pub(super) async fn handle() -> Response {
    redirect(GOOGLE_PLAY)
}
