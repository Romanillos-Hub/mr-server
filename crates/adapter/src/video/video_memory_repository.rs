//! In-memory repository and read model: the fake of component tests, held to
//! the same contract suite as the SQL ones.
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};

use async_trait::async_trait;
use uuid::Uuid;

use app::{
    io::VideoView,
    query::{CreationSort, VideoReadModel},
};
use common::{
    messaging::{Envelope, to_envelopes},
    paginate::{Page, SortKey, SortedCursor, SortedRequest},
};
use domain::{
    Actor,
    comment::{Comment, CommentId},
    must_be_admin,
    video::{
        QrCode, Video, VideoDeleteFn, VideoError, VideoEvent, VideoId, VideoRepository,
        VideoUpdateFn,
    },
};

/// Holds the comments too (`CommentMemoryRepository` is a view of it):
/// deleting a video and its comments is one step, as in a transaction.
#[derive(Default)]
pub struct VideoMemoryRepository {
    state: Mutex<State>,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) videos: HashMap<VideoId, Video>,
    pub(crate) comments: HashMap<CommentId, Comment>,
    pub(crate) outbox: Vec<Envelope>,
}

impl State {
    /// What the unique columns do.
    fn check_unique(&self, video: &Video) -> Result<(), VideoError> {
        let Some(code) = &video.content().qr_code else {
            return Ok(());
        };
        let taken = self.videos.values().any(|other| {
            other.id() != video.id() && other.content().qr_code.as_ref() == Some(code)
        });
        if taken {
            Err(VideoError::QrCodeTaken)
        } else {
            Ok(())
        }
    }
}

fn position(_: CreationSort, video: &VideoView) -> (SortKey, Uuid) {
    (SortKey::Time(video.created_at), video.id.as_uuid())
}

impl VideoMemoryRepository {
    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Events "published" so far, the comments' included, for assertions in
    /// tests.
    pub fn outbox(&self) -> Vec<Envelope> {
        self.state().outbox.clone()
    }
}

#[async_trait]
impl VideoRepository for VideoMemoryRepository {
    async fn add(&self, video: &Video, events: &[VideoEvent]) -> Result<(), VideoError> {
        let mut state = self.state();
        if state.videos.contains_key(&video.id()) {
            return Err(VideoError::AlreadyExists);
        }
        state.check_unique(video)?;
        state.videos.insert(video.id(), video.clone());
        state.outbox.extend(to_envelopes(events));
        Ok(())
    }

    async fn update(
        &self,
        id: VideoId,
        actor: &Actor,
        f: VideoUpdateFn<'_>,
    ) -> Result<Video, VideoError> {
        must_be_admin(actor)?;
        // Holding the lock for the whole update is this backend's transaction.
        let mut state = self.state();
        let mut video = state.videos.get(&id).ok_or(VideoError::NotFound)?.clone();
        let events = f(&mut video)?; // on error the working copy is discarded
        state.check_unique(&video)?;
        state.videos.insert(id, video.clone());
        state.outbox.extend(to_envelopes(&events));
        Ok(video)
    }

    async fn delete(
        &self,
        id: VideoId,
        actor: &Actor,
        f: VideoDeleteFn<'_>,
    ) -> Result<(), VideoError> {
        must_be_admin(actor)?;
        let mut state = self.state();
        let events = f(state.videos.get(&id).ok_or(VideoError::NotFound)?)?;
        state.videos.remove(&id);
        state.comments.retain(|_, comment| comment.video() != id);
        state.outbox.extend(to_envelopes(&events));
        Ok(())
    }
}

#[async_trait]
impl VideoReadModel for VideoMemoryRepository {
    async fn list(
        &self,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<VideoView, SortedCursor>, VideoError> {
        let videos = self.state().videos.values().map(VideoView::from).collect();
        Ok(page.page_of_all(videos, position))
    }

    async fn by_id(&self, id: VideoId) -> Result<VideoView, VideoError> {
        let state = self.state();
        let video = state.videos.get(&id).ok_or(VideoError::NotFound)?;
        Ok(VideoView::from(video))
    }

    async fn by_qr_code(&self, code: &QrCode) -> Result<Option<VideoView>, VideoError> {
        let state = self.state();
        let mut videos = state.videos.values();
        let found = videos.find(|video| video.content().qr_code.as_ref() == Some(code));
        Ok(found.map(VideoView::from))
    }

    async fn by_ids(&self, ids: &[VideoId]) -> Result<Vec<VideoView>, VideoError> {
        let state = self.state();
        let found = ids.iter().filter_map(|id| state.videos.get(id));
        Ok(found.map(VideoView::from).collect())
    }
}
