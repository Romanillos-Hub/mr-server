//! `PATCH /links/{id}`: change what is sent and keep the rest.
use app::{command::EditLink, io::LinkView};
use axum::extract::{Path, State, rejection::PathRejection};
use common::{
    auth::AuthActor,
    error::{ApiError, InvalidAttributes},
    jsonapi::{Document, RequestDocument, nullable, present},
};
use domain::{
    WebAddress,
    link::{LinkChanges, LinkDescription, LinkIcon, LinkId, LinkKind, LinkName},
};
use serde::Deserialize;

use super::link_resource::{LINKS, LinkResource, link_resource};
use crate::http::HttpState;

/// The attributes of `EditLinkDocument`. `description` is the one that can
/// be emptied, so it tells absent (`None`) from `null` (`Some(None)`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditLinkAttributes {
    #[serde(default, deserialize_with = "present")]
    kind: Option<String>,
    #[serde(default, deserialize_with = "present")]
    name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    icon: Option<String>,
    #[serde(default, deserialize_with = "present")]
    href: Option<String>,
    #[expect(clippy::option_option, reason = "absent, null and a value")]
    #[serde(default, deserialize_with = "nullable")]
    description: Option<Option<String>>,
}

impl EditLinkAttributes {
    fn check(&self, invalid: &mut InvalidAttributes) -> Option<LinkChanges> {
        let kind = self.kind.as_deref().map(LinkKind::new).transpose();
        let kind = invalid.check("kind", kind);
        let name = self.name.as_deref().map(LinkName::new).transpose();
        let name = invalid.check("name", name);
        let icon = self.icon.as_deref().map(LinkIcon::new).transpose();
        let icon = invalid.check("icon", icon);
        let href = self.href.as_deref().map(WebAddress::new).transpose();
        let href = invalid.check("href", href);
        let description = self.description.as_ref();
        let description = description
            .map(|text| LinkDescription::optional(text.as_deref().unwrap_or("")))
            .transpose();
        let description = invalid.check("description", description);
        Some(LinkChanges {
            kind: kind?,
            name: name?,
            icon: icon?,
            href: href?,
            description: description?,
        })
    }
}

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    id: Result<Path<LinkId>, PathRejection>,
    document: RequestDocument,
) -> Result<Document<LinkResource>, ApiError> {
    let Path(link_id) = id.map_err(ApiError::invalid_request)?;
    let sent: EditLinkAttributes = document.update(&LINKS, link_id)?;
    let mut invalid = InvalidAttributes::default();
    let Some(changes) = sent.check(&mut invalid) else {
        return Err(invalid.into());
    };
    let cmd = EditLink {
        link_id,
        actor,
        changes,
    };
    let link = state.app.command.edit_link.handle(cmd).await?;
    Ok(Document::new(link_resource(LinkView::from(&link))))
}
