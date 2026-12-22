use domain::{
    comment::{Comment, CommentId, CommentState},
    video::VideoId,
};
use time::OffsetDateTime;

/// A comment as the queries return it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentView {
    pub id: CommentId,
    pub video_id: VideoId,
    pub name: String,
    pub text: String,
    pub state: CommentState,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl From<&Comment> for CommentView {
    fn from(comment: &Comment) -> Self {
        Self {
            id: comment.id(),
            video_id: comment.video(),
            name: comment.name().as_str().to_owned(),
            text: comment.text().as_str().to_owned(),
            state: comment.state(),
            created_at: comment.created_at(),
            updated_at: comment.updated_at(),
        }
    }
}
