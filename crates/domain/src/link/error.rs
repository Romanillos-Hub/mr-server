//! What can go wrong with a link.
use common::error::as_param;

use super::{LinkDescription, LinkIcon, LinkKind, LinkName};
use crate::{AdminsOnly, BoxError, DomainError, ErrorKind};

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    #[error("a link needs a kind")]
    KindRequired,
    #[error("the kind can have at most {max} characters", max = LinkKind::MAX_CHARS)]
    KindTooLong,
    #[error("a link needs a name")]
    NameRequired,
    #[error("the name can have at most {max} characters", max = LinkName::MAX_CHARS)]
    NameTooLong,
    #[error("a link needs an icon")]
    IconRequired,
    #[error("the icon can have at most {max} characters", max = LinkIcon::MAX_CHARS)]
    IconTooLong,
    #[error("the description can have at most {max} characters", max = LinkDescription::MAX_CHARS)]
    DescriptionTooLong,
    #[error("a link with this id already exists")]
    AlreadyExists,
    #[error("link not found")]
    NotFound,
    #[error("only an administrator can do this")]
    AdminsOnly,
    /// Infrastructure failure surfaced by an adapter. Never built in the domain.
    #[error("infrastructure failure")]
    Infra(#[source] BoxError),
}

impl DomainError for LinkError {
    fn slug(&self) -> &'static str {
        match self {
            Self::KindRequired => "link-kind-required",
            Self::KindTooLong => "link-kind-too-long",
            Self::NameRequired => "link-name-required",
            Self::NameTooLong => "link-name-too-long",
            Self::IconRequired => "link-icon-required",
            Self::IconTooLong => "link-icon-too-long",
            Self::DescriptionTooLong => "link-description-too-long",
            Self::AlreadyExists => "link-already-exists",
            Self::NotFound => "link-not-found",
            Self::AdminsOnly => "admins-only",
            Self::Infra(_) => "internal-error",
        }
    }

    fn params(&self) -> Vec<(&'static str, i64)> {
        match self {
            Self::KindTooLong => vec![("max", as_param(LinkKind::MAX_CHARS))],
            Self::NameTooLong => vec![("max", as_param(LinkName::MAX_CHARS))],
            Self::IconTooLong => vec![("max", as_param(LinkIcon::MAX_CHARS))],
            Self::DescriptionTooLong => vec![("max", as_param(LinkDescription::MAX_CHARS))],
            _ => vec![],
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::KindRequired
            | Self::KindTooLong
            | Self::NameRequired
            | Self::NameTooLong
            | Self::IconRequired
            | Self::IconTooLong
            | Self::DescriptionTooLong => ErrorKind::IncorrectInput,
            Self::AlreadyExists => ErrorKind::Conflict,
            Self::NotFound => ErrorKind::NotFound,
            Self::AdminsOnly => ErrorKind::Forbidden,
            Self::Infra(_) => ErrorKind::Internal,
        }
    }
}

impl From<AdminsOnly> for LinkError {
    fn from(_: AdminsOnly) -> Self {
        Self::AdminsOnly
    }
}

impl LinkError {
    pub fn infra(e: impl Into<BoxError>) -> Self {
        Self::Infra(e.into())
    }
}
