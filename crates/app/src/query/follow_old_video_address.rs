use std::sync::Arc;

use super::VideoReadModel;
use domain::video::{QrCode, VideoError, VideoId};

/// The video an address of the old API was about: `text` is the id it had
/// there, or else its QR code.
pub struct FollowOldVideoAddress {
    pub text: String,
}

pub struct FollowOldVideoAddressHandler {
    videos_read: Arc<dyn VideoReadModel>,
}

impl FollowOldVideoAddressHandler {
    pub fn new(videos_read: Arc<dyn VideoReadModel>) -> Self {
        Self { videos_read }
    }

    #[tracing::instrument(
        name = "query.follow_old_video_address",
        skip_all,
        err(level = "debug")
    )]
    pub async fn handle(&self, q: FollowOldVideoAddress) -> Result<VideoId, VideoError> {
        if let Some(id) = VideoId::from_old_id(&q.text) {
            match self.videos_read.by_id(id).await {
                Err(VideoError::NotFound) => {}
                found => return found.map(|video| video.id),
            }
        }
        // A code nobody could have is a video nobody finds.
        let code = QrCode::new(&q.text).map_err(|_| VideoError::NotFound)?;
        let video = self.videos_read.by_qr_code(&code).await?;
        video.map(|video| video.id).ok_or(VideoError::NotFound)
    }
}
