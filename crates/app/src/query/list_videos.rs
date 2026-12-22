use std::sync::Arc;

use super::{CreationSort, VideoReadModel};
use crate::io::VideoView;
use common::paginate::{Page, SortedCursor, SortedRequest};
use domain::video::VideoError;

pub struct ListVideos {
    pub page: SortedRequest<CreationSort>,
}

pub struct ListVideosHandler {
    videos_read: Arc<dyn VideoReadModel>,
}

impl ListVideosHandler {
    pub fn new(videos_read: Arc<dyn VideoReadModel>) -> Self {
        Self { videos_read }
    }

    #[tracing::instrument(name = "query.list_videos", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: ListVideos) -> Result<Page<VideoView, SortedCursor>, VideoError> {
        self.videos_read.list(&q.page).await
    }
}
