//! Facts about comments, as a wire contract: see `video/event.rs`. They never
//! carry the name or the text: those are personal data, and an event is kept
//! after its comment is deleted.
use serde::{Deserialize, Serialize};

use super::CommentId;
use crate::{UserId, video::VideoId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentSent {
    pub comment_id: CommentId,
    pub video_id: VideoId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentApproved {
    pub comment_id: CommentId,
    pub video_id: VideoId,
    pub approved_by: UserId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentUnapproved {
    pub comment_id: CommentId,
    pub video_id: VideoId,
    pub unapproved_by: UserId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentDeleted {
    pub comment_id: CommentId,
    pub video_id: VideoId,
    pub deleted_by: UserId,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CommentEvent {
    Sent(CommentSent),
    Approved(CommentApproved),
    Unapproved(CommentUnapproved),
    Deleted(CommentDeleted),
}

impl CommentEvent {
    pub const SENT: &'static str = "comments.CommentSent";
    pub const APPROVED: &'static str = "comments.CommentApproved";
    pub const UNAPPROVED: &'static str = "comments.CommentUnapproved";
    pub const DELETED: &'static str = "comments.CommentDeleted";
}

impl common::messaging::DomainEvent for CommentEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Sent(_) => Self::SENT,
            Self::Approved(_) => Self::APPROVED,
            Self::Unapproved(_) => Self::UNAPPROVED,
            Self::Deleted(_) => Self::DELETED,
        }
    }

    fn payload(&self) -> serde_json::Value {
        let v = match self {
            Self::Sent(e) => serde_json::to_value(e),
            Self::Approved(e) => serde_json::to_value(e),
            Self::Unapproved(e) => serde_json::to_value(e),
            Self::Deleted(e) => serde_json::to_value(e),
        };
        v.expect("events are plain data and always serialize")
    }
}
