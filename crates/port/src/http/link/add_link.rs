//! `POST /links`: add a general link.
use app::{command::AddLink, io::LinkView};
use axum::{
    extract::{OriginalUri, State},
    response::Response,
};
use common::{
    auth::AuthActor,
    error::{ApiError, InvalidAttributes},
    jsonapi::{Document, RequestDocument},
};
use domain::link::{LinkError, LinkId};

use super::{
    SentLinkContent,
    link_resource::{LINKS, link_resource},
};
use crate::http::HttpState;

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    OriginalUri(uri): OriginalUri,
    document: RequestDocument,
) -> Result<Response, ApiError> {
    let (link_id, sent): (LinkId, SentLinkContent) = document.create(&LINKS)?;
    let mut invalid = InvalidAttributes::default();
    let Some(content) = sent.check("", &mut invalid) else {
        return Err(invalid.into());
    };
    let cmd = AddLink {
        link_id,
        actor,
        content,
    };
    let link = state.app.command.add_link.handle(cmd).await;
    let link = link.map_err(|e| match e {
        LinkError::AlreadyExists => ApiError::from(e).at("/data/id"),
        e => e.into(),
    })?;
    Ok(Document::new(link_resource(LinkView::from(&link))).created(&uri))
}
