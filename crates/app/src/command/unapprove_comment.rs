use std::sync::Arc;

use crate::Clock;
use domain::{
    Actor,
    comment::{Comment, CommentError, CommentId, CommentRepository},
};

pub struct UnapproveComment {
    pub comment_id: CommentId,
    pub actor: Actor,
}

pub struct UnapproveCommentHandler {
    repo: Arc<dyn CommentRepository>,
    clock: Arc<dyn Clock>,
}

impl UnapproveCommentHandler {
    pub fn new(repo: Arc<dyn CommentRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.unapprove_comment", skip_all, err(level = "debug"),
        fields(comment_id = %cmd.comment_id))]
    pub async fn handle(&self, cmd: UnapproveComment) -> Result<Comment, CommentError> {
        let now = self.clock.now();
        let UnapproveComment { comment_id, actor } = cmd;
        self.repo
            .update(
                comment_id,
                &actor,
                Box::new(move |comment| Ok(comment.unapprove(&actor, now))),
            )
            .await
    }
}
