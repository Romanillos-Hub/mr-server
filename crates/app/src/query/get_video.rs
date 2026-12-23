use std::sync::Arc;

use super::VideoReadModel;
use crate::io::VideoView;
use domain::video::{VideoError, VideoId};

pub struct GetVideo {
    pub video_id: VideoId,
}

pub struct GetVideoHandler {
    videos_read: Arc<dyn VideoReadModel>,
}

impl GetVideoHandler {
    pub fn new(videos_read: Arc<dyn VideoReadModel>) -> Self {
        Self { videos_read }
    }

    #[tracing::instrument(name = "query.get_video", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: GetVideo) -> Result<VideoView, VideoError> {
        self.videos_read.by_id(q.video_id).await
    }
}
