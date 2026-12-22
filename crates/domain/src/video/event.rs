//! Facts about videos, in the past tense. They are a wire contract, so they
//! carry primitives and ids, never other value objects. Besides the ids, they
//! are the only domain types that derive serde. Never rename one in
//! production: add `...V2`.
use serde::{Deserialize, Serialize};

use super::VideoId;
use crate::UserId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoAdded {
    pub video_id: VideoId,
    pub added_by: UserId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoEdited {
    pub video_id: VideoId,
    pub edited_by: UserId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoDeleted {
    pub video_id: VideoId,
    pub deleted_by: UserId,
}

#[derive(Debug, Clone, PartialEq)]
pub enum VideoEvent {
    Added(VideoAdded),
    Edited(VideoEdited),
    Deleted(VideoDeleted),
}

impl VideoEvent {
    pub const ADDED: &'static str = "videos.VideoAdded";
    pub const EDITED: &'static str = "videos.VideoEdited";
    pub const DELETED: &'static str = "videos.VideoDeleted";
}

impl common::messaging::DomainEvent for VideoEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Added(_) => Self::ADDED,
            Self::Edited(_) => Self::EDITED,
            Self::Deleted(_) => Self::DELETED,
        }
    }

    fn payload(&self) -> serde_json::Value {
        let v = match self {
            Self::Added(e) => serde_json::to_value(e),
            Self::Edited(e) => serde_json::to_value(e),
            Self::Deleted(e) => serde_json::to_value(e),
        };
        v.expect("events are plain data and always serialize")
    }
}
