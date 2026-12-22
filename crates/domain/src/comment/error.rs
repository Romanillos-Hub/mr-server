//! What can go wrong with a comment.
use common::error::as_param;

use super::{CommentName, CommentText};
use crate::{AdminsOnly, BoxError, DomainError, ErrorKind};

#[derive(Debug, thiserror::Error)]
pub enum CommentError {
    #[error("a comment needs a name")]
    NameRequired,
    #[error("the name can have at most {max} characters", max = CommentName::MAX_CHARS)]
    NameTooLong,
    #[error("a comment needs a text")]
    TextRequired,
    #[error("the text can have at most {max} characters", max = CommentText::MAX_CHARS)]
    TextTooLong,
    #[error("there is no such video")]
    VideoUnknown,
    #[error("a comment with this id already exists")]
    AlreadyExists,
    /// Also the answer for a pending one, to anyone who is not an admin.
    #[error("comment not found")]
    NotFound,
    #[error("only an administrator can do this")]
    AdminsOnly,
    /// Infrastructure failure surfaced by an adapter. Never built in the domain.
    #[error("infrastructure failure")]
    Infra(#[source] BoxError),
}

impl DomainError for CommentError {
    fn slug(&self) -> &'static str {
        match self {
            Self::NameRequired => "comment-name-required",
            Self::NameTooLong => "comment-name-too-long",
            Self::TextRequired => "comment-text-required",
            Self::TextTooLong => "comment-text-too-long",
            Self::VideoUnknown => "comment-video-unknown",
            Self::AlreadyExists => "comment-already-exists",
            Self::NotFound => "comment-not-found",
            Self::AdminsOnly => "admins-only",
            Self::Infra(_) => "internal-error",
        }
    }

    fn params(&self) -> Vec<(&'static str, i64)> {
        match self {
            Self::NameTooLong => vec![("max", as_param(CommentName::MAX_CHARS))],
            Self::TextTooLong => vec![("max", as_param(CommentText::MAX_CHARS))],
            _ => vec![],
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::NameRequired
            | Self::NameTooLong
            | Self::TextRequired
            | Self::TextTooLong
            | Self::VideoUnknown => ErrorKind::IncorrectInput,
            Self::AlreadyExists => ErrorKind::Conflict,
            Self::NotFound => ErrorKind::NotFound,
            Self::AdminsOnly => ErrorKind::Forbidden,
            Self::Infra(_) => ErrorKind::Internal,
        }
    }
}

impl From<AdminsOnly> for CommentError {
    fn from(_: AdminsOnly) -> Self {
        Self::AdminsOnly
    }
}

impl CommentError {
    pub fn infra(e: impl Into<BoxError>) -> Self {
        Self::Infra(e.into())
    }
}
