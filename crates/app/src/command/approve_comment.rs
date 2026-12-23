use std::sync::Arc;

use crate::Clock;
use domain::{
    Actor,
    comment::{Comment, CommentError, CommentId, CommentRepository},
};

pub struct ApproveComment {
    pub comment_id: CommentId,
    pub actor: Actor,
}

pub struct ApproveCommentHandler {
    repo: Arc<dyn CommentRepository>,
    clock: Arc<dyn Clock>,
}

impl ApproveCommentHandler {
    pub fn new(repo: Arc<dyn CommentRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.approve_comment", skip_all, err(level = "debug"),
        fields(comment_id = %cmd.comment_id))]
    pub async fn handle(&self, cmd: ApproveComment) -> Result<Comment, CommentError> {
        let now = self.clock.now();
        let ApproveComment { comment_id, actor } = cmd;
        self.repo
            .update(
                comment_id,
                &actor,
                Box::new(move |comment| Ok(comment.approve(&actor, now))),
            )
            .await
    }
}
