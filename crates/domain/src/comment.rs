//! What someone says about a video, without an account. It waits until an
//! admin approves it; meanwhile, to anyone else, it does not exist.
use time::OffsetDateTime;

mod access_policy;
mod comment_id;
mod comment_name;
mod comment_state;
mod comment_text;
mod error;
mod event;
mod factory;
mod repository;
mod update;

pub use self::{
    access_policy::can_view, comment_id::CommentId, comment_name::CommentName,
    comment_state::CommentState, comment_text::CommentText, error::CommentError, event::*,
    factory::CommentRecord, repository::*,
};
use crate::video::VideoId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    id: CommentId,
    video: VideoId,
    name: CommentName,
    text: CommentText,
    state: CommentState,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl Comment {
    pub fn id(&self) -> CommentId {
        self.id
    }
    pub fn video(&self) -> VideoId {
        self.video
    }
    pub fn name(&self) -> &CommentName {
        &self.name
    }
    pub fn text(&self) -> &CommentText {
        &self.text
    }
    pub fn state(&self) -> CommentState {
        self.state
    }
    pub fn created_at(&self) -> OffsetDateTime {
        self.created_at
    }
    pub fn updated_at(&self) -> OffsetDateTime {
        self.updated_at
    }
}
