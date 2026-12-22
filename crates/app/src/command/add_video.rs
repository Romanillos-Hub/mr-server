use std::sync::Arc;

use crate::Clock;
use domain::{
    Actor,
    video::{Video, VideoContent, VideoError, VideoId, VideoRepository},
};

pub struct AddVideo {
    pub video_id: VideoId,
    pub actor: Actor,
    pub content: VideoContent,
}

pub struct AddVideoHandler {
    repo: Arc<dyn VideoRepository>,
    clock: Arc<dyn Clock>,
}

impl AddVideoHandler {
    pub fn new(repo: Arc<dyn VideoRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.add_video", skip_all, err(level = "debug"),
        fields(video_id = %cmd.video_id))]
    pub async fn handle(&self, cmd: AddVideo) -> Result<Video, VideoError> {
        let (video, events) = Video::add(cmd.video_id, &cmd.actor, cmd.content, self.clock.now())?;
        self.repo.add(&video, &events).await?;
        Ok(video)
    }
}
