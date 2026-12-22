use std::sync::Arc;

use crate::Clock;
use domain::{
    Actor,
    video::{Video, VideoChanges, VideoError, VideoId, VideoRepository},
};

pub struct EditVideo {
    pub video_id: VideoId,
    pub actor: Actor,
    pub changes: VideoChanges,
}

pub struct EditVideoHandler {
    repo: Arc<dyn VideoRepository>,
    clock: Arc<dyn Clock>,
}

impl EditVideoHandler {
    pub fn new(repo: Arc<dyn VideoRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.edit_video", skip_all, err(level = "debug"),
        fields(video_id = %cmd.video_id))]
    pub async fn handle(&self, cmd: EditVideo) -> Result<Video, VideoError> {
        let now = self.clock.now();
        let EditVideo {
            video_id,
            actor,
            changes,
        } = cmd;
        self.repo
            .update(
                video_id,
                &actor,
                Box::new(move |video| Ok(video.edit(&actor, changes, now))),
            )
            .await
    }
}
