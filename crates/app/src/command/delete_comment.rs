use std::sync::Arc;

use domain::{
    Actor,
    comment::{CommentError, CommentId, CommentRepository},
};

pub struct DeleteComment {
    pub comment_id: CommentId,
    pub actor: Actor,
}

pub struct DeleteCommentHandler {
    repo: Arc<dyn CommentRepository>,
}

impl DeleteCommentHandler {
    pub fn new(repo: Arc<dyn CommentRepository>) -> Self {
        Self { repo }
    }

    #[tracing::instrument(name = "command.delete_comment", skip_all, err(level = "debug"),
        fields(comment_id = %cmd.comment_id))]
    pub async fn handle(&self, cmd: DeleteComment) -> Result<(), CommentError> {
        let DeleteComment { comment_id, actor } = cmd;
        self.repo
            .delete(
                comment_id,
                &actor,
                Box::new(move |comment| Ok(comment.delete(&actor))),
            )
            .await
    }
}
