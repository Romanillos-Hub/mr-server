use std::sync::Arc;

use crate::Clock;
use domain::{
    comment::{Comment, CommentError, CommentId, CommentName, CommentRepository, CommentText},
    video::VideoId,
};

/// By anyone: there is no `Actor`.
pub struct SendComment {
    pub comment_id: CommentId,
    pub video_id: VideoId,
    pub name: CommentName,
    pub text: CommentText,
}

pub struct SendCommentHandler {
    repo: Arc<dyn CommentRepository>,
    clock: Arc<dyn Clock>,
}

impl SendCommentHandler {
    pub fn new(repo: Arc<dyn CommentRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.send_comment", skip_all, err(level = "debug"),
        fields(comment_id = %cmd.comment_id))]
    pub async fn handle(&self, cmd: SendComment) -> Result<Comment, CommentError> {
        let now = self.clock.now();
        let (comment, events) =
            Comment::send(cmd.comment_id, cmd.video_id, cmd.name, cmd.text, now);
        self.repo.add(&comment, &events).await?;
        Ok(comment)
    }
}
