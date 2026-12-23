//! `LinkResource` of `api/openapi/link.yaml`.
use app::io::LinkView;
use common::jsonapi::{Resource, ResourceType};
use serde::Serialize;
use time::OffsetDateTime;

use super::LinkContentAttributes;

pub(super) const LINKS: ResourceType = ResourceType {
    name: "links",
    read_only: &["createdAt", "updatedAt"],
};

pub(super) type LinkResource = Resource<LinkAttributes>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LinkAttributes {
    #[serde(flatten)]
    content: LinkContentAttributes,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

pub(super) fn link_resource(link: LinkView) -> LinkResource {
    let attributes = LinkAttributes {
        content: link.content.into(),
        created_at: link.created_at,
        updated_at: link.updated_at,
    };
    Resource::new(&LINKS, link.id, attributes)
}
