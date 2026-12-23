use std::sync::Arc;

use domain::{
    Actor,
    video::{VideoError, VideoId, VideoRepository},
};

/// With its links and its comments.
pub struct DeleteVideo {
    pub video_id: VideoId,
    pub actor: Actor,
}

pub struct DeleteVideoHandler {
    repo: Arc<dyn VideoRepository>,
}

impl DeleteVideoHandler {
    pub fn new(repo: Arc<dyn VideoRepository>) -> Self {
        Self { repo }
    }

    #[tracing::instrument(name = "command.delete_video", skip_all, err(level = "debug"),
        fields(video_id = %cmd.video_id))]
    pub async fn handle(&self, cmd: DeleteVideo) -> Result<(), VideoError> {
        let DeleteVideo { video_id, actor } = cmd;
        self.repo
            .delete(
                video_id,
                &actor,
                Box::new(move |video| Ok(video.delete(&actor))),
            )
            .await
    }
}
