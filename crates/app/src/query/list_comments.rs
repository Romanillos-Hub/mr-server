use std::sync::Arc;

use super::{CommentReadModel, CreationSort, VideoReadModel};
use crate::io::{CommentView, VideoView};
use common::paginate::{Page, SortedCursor, SortedRequest};
use domain::{
    Viewer,
    comment::{CommentError, CommentState},
    video::VideoId,
};

pub struct CommentList {
    pub page: Page<CommentView, SortedCursor>,
    /// Each video once, if they were asked for.
    pub videos: Option<Vec<VideoView>>,
}

pub struct ListComments {
    pub viewer: Viewer,
    pub state: Option<CommentState>,
    pub video: Option<VideoId>,
    pub page: SortedRequest<CreationSort>,
    pub with_videos: bool,
}

pub struct ListCommentsHandler {
    comments_read: Arc<dyn CommentReadModel>,
    videos_read: Arc<dyn VideoReadModel>,
}

impl ListCommentsHandler {
    pub fn new(
        comments_read: Arc<dyn CommentReadModel>,
        videos_read: Arc<dyn VideoReadModel>,
    ) -> Self {
        Self {
            comments_read,
            videos_read,
        }
    }

    #[tracing::instrument(name = "query.list_comments", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: ListComments) -> Result<CommentList, CommentError> {
        let page = self
            .comments_read
            .visible_to(&q.viewer, q.state, q.video, &q.page)
            .await?;
        let videos = if q.with_videos {
            // One more query for the whole page, never one per row.
            let mut ids: Vec<_> = page.items.iter().map(|comment| comment.video_id).collect();
            ids.sort_unstable();
            ids.dedup();
            let found = self.videos_read.by_ids(&ids).await;
            Some(found.map_err(CommentError::infra)?)
        } else {
            None
        };
        Ok(CommentList { page, videos })
    }
}
