use std::{sync::Arc, time::Duration};

use super::VideoReadModel;
use domain::video::{QrCode, VideoError};

/// Where a panel leads when no video has its code, or nobody can say.
const BLOG: &str = "https://blog.romanillos.net";

/// How long someone standing in front of a panel waits for the database.
const PATIENCE: Duration = Duration::from_millis(2_500);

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

    /// It cannot fail: whoever scans a panel gets the blog, and the failure
    /// goes to the log.
    #[tracing::instrument(name = "query.follow_video_qr", skip_all)]
    pub async fn handle(&self, q: FollowVideoQr) -> String {
        let post = match tokio::time::timeout(PATIENCE, self.post_of(&q.code)).await {
            Ok(Ok(post)) => post,
            Ok(Err(error)) => {
                tracing::error!(error = ?error, "a panel leads to the blog: its video could not be read");
                None
            }
            Err(_) => {
                tracing::error!(
                    waited = ?PATIENCE,
                    "a panel leads to the blog: the database did not answer in time"
                );
                None
            }
        };
        post.unwrap_or_else(|| BLOG.to_owned())
    }

    async fn post_of(&self, code: &str) -> Result<Option<String>, VideoError> {
        // What is not a code is one that no video has.
        let Ok(code) = QrCode::new(code) else {
            return Ok(None);
        };
        let video = self.videos_read.by_qr_code(&code).await?;
        Ok(video.map(|video| video.post_url))
    }
}
