//! A general link of the village: the blog, its history. What it says,
//! `LinkContent`, is also what each link of a video says (`video::VideoLinks`).
//! The light version of an aggregate: no events, because nothing follows from
//! a link.
use time::OffsetDateTime;

mod error;
mod factory;
mod link_description;
mod link_icon;
mod link_id;
mod link_kind;
mod link_name;
mod repository;
mod update;

pub use self::{
    error::LinkError, link_description::LinkDescription, link_icon::LinkIcon, link_id::LinkId,
    link_kind::LinkKind, link_name::LinkName, repository::*, update::LinkChanges,
};
use crate::WebAddress;

/// Every value is valid on its own and no rule ties two of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkContent {
    pub kind: LinkKind,
    pub name: LinkName,
    pub icon: LinkIcon,
    pub href: WebAddress,
    pub description: Option<LinkDescription>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    id: LinkId,
    content: LinkContent,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl Link {
    pub fn id(&self) -> LinkId {
        self.id
    }
    pub fn content(&self) -> &LinkContent {
        &self.content
    }
    pub fn created_at(&self) -> OffsetDateTime {
        self.created_at
    }
    pub fn updated_at(&self) -> OffsetDateTime {
        self.updated_at
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn content(name: &str, href: &str) -> LinkContent {
        LinkContent {
            kind: LinkKind::new("video").unwrap(),
            name: LinkName::new(name).unwrap(),
            icon: LinkIcon::new("video").unwrap(),
            href: WebAddress::new(href).unwrap(),
            description: None,
        }
    }
}
