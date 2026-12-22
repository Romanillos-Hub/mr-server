use std::sync::Arc;

use super::CommentReadModel;
use crate::io::CommentView;
use domain::{
    Viewer,
    comment::{CommentError, CommentId},
};

pub struct GetComment {
    pub comment_id: CommentId,
    pub viewer: Viewer,
}

pub struct GetCommentHandler {
    comments_read: Arc<dyn CommentReadModel>,
}

impl GetCommentHandler {
    pub fn new(comments_read: Arc<dyn CommentReadModel>) -> Self {
        Self { comments_read }
    }

    #[tracing::instrument(name = "query.get_comment", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: GetComment) -> Result<CommentView, CommentError> {
        self.comments_read.by_id(q.comment_id, &q.viewer).await
    }
}
