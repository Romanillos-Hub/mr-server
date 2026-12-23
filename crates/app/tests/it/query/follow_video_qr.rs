use std::{future::pending, sync::Arc, time::Duration};

use app::{
    command::DeleteVideo,
    io::VideoView,
    query::{CreationSort, FollowVideoQr, FollowVideoQrHandler, VideoReadModel},
};
use common::paginate::{Page, SortedCursor, SortedRequest};
use domain::video::{QrCode, VideoError, VideoId};
use tokio::time::Instant;

use crate::memory_application::{MemoryApplication, POST, admin};

#[tokio::test]
async fn a_panel_always_leads_somewhere() {
    let m = MemoryApplication::new();
    let video_id = m.add_video("codigo-lavadero").await;
    let follow = async |code: &str| {
        let query = FollowVideoQr {
            code: code.to_owned(),
        };
        m.app.query.follow_video_qr.handle(query).await
    };
    assert_eq!(follow("codigo-lavadero").await, POST);
    for unknown in ["", "no-existe", "no/es un código"] {
        assert_eq!(follow(unknown).await, "https://blog.romanillos.net");
    }
    let actor = admin();
    let cmd = DeleteVideo { video_id, actor };
    m.app.command.delete_video.handle(cmd).await.unwrap();
    assert_eq!(
        follow("codigo-lavadero").await,
        "https://blog.romanillos.net"
    );
}

/// A database that fails, or that never answers.
#[derive(Clone, Copy)]
enum Broken {
    Fails,
    Hangs,
}

#[async_trait::async_trait]
impl VideoReadModel for Broken {
    async fn by_qr_code(&self, _: &QrCode) -> Result<Option<VideoView>, VideoError> {
        match self {
            Self::Fails => Err(VideoError::infra("connection refused")),
            Self::Hangs => pending().await,
        }
    }
    async fn list(
        &self,
        _: &SortedRequest<CreationSort>,
    ) -> Result<Page<VideoView, SortedCursor>, VideoError> {
        unreachable!()
    }
    async fn by_id(&self, _: VideoId) -> Result<VideoView, VideoError> {
        unreachable!()
    }
    async fn by_ids(&self, _: &[VideoId]) -> Result<Vec<VideoView>, VideoError> {
        unreachable!()
    }
}

/// The clock of the test jumps to the end of each wait.
#[tokio::test(start_paused = true)]
async fn without_a_database_a_panel_leads_to_the_blog_and_soon() {
    for (broken, longest) in [(Broken::Fails, 0), (Broken::Hangs, 3)] {
        let handler = FollowVideoQrHandler::new(Arc::new(broken));
        let started = Instant::now();
        let query = FollowVideoQr {
            code: "codigo-lavadero".to_owned(),
        };
        assert_eq!(handler.handle(query).await, "https://blog.romanillos.net");
        assert!(started.elapsed() <= Duration::from_secs(longest));
    }
}
