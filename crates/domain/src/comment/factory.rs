//! The two ways a `Comment` comes into existence: sent by anyone, or
//! rehydrated from storage.
use time::OffsetDateTime;

use super::{
    Comment, CommentEvent, CommentId, CommentName, CommentSent, CommentState, CommentText,
};
use crate::video::VideoId;

/// Every field, as a repository stored it.
pub struct CommentRecord {
    pub id: CommentId,
    pub video: VideoId,
    pub name: CommentName,
    pub text: CommentText,
    pub state: CommentState,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl Comment {
    /// By anyone, so there is no `Actor`. It always starts pending.
    pub fn send(
        id: CommentId,
        video: VideoId,
        name: CommentName,
        text: CommentText,
        now: OffsetDateTime,
    ) -> (Self, Vec<CommentEvent>) {
        let comment = Self {
            id,
            video,
            name,
            text,
            state: CommentState::Pending,
            created_at: now,
            updated_at: now,
        };
        let event = CommentEvent::Sent(CommentSent {
            comment_id: id,
            video_id: video,
        });
        (comment, vec![event])
    }

    /// Rehydration constructor, for repositories only.
    pub fn rehydrate(record: CommentRecord) -> Self {
        Self {
            id: record.id,
            video: record.video,
            name: record.name,
            text: record.text,
            state: record.state,
            created_at: record.created_at,
            updated_at: record.updated_at,
        }
    }
}
