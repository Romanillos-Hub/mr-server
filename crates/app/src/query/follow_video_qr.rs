use std::sync::Arc;

use super::VideoReadModel;
use domain::video::{QrCode, VideoError};

/// Where a panel leads when no video has its code.
const BLOG: &str = "https://blog.romanillos.net";

/// Where the QR code of a panel leads: always somewhere.
pub struct FollowVideoQr {
    pub code: String,
}

pub struct FollowVideoQrHandler {
    videos_read: Arc<dyn VideoReadModel>,
}

impl FollowVideoQrHandler {
    pub fn new(videos_read: Arc<dyn VideoReadModel>) -> Self {
        Self { videos_read }
    }

    #[tracing::instrument(name = "query.follow_video_qr", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: FollowVideoQr) -> Result<String, VideoError> {
        let video = match QrCode::new(&q.code) {
            Ok(code) => self.videos_read.by_qr_code(&code).await?,
            // No video can have it.
            Err(_) => None,
        };
        Ok(video.map_or_else(|| BLOG.to_owned(), |video| video.post_url))
    }
}
