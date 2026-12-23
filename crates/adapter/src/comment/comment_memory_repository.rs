//! In-memory repository and read model: the fake of component tests, held to
//! the same contract suite as the SQL ones.
use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use app::{
    io::CommentView,
    query::{CommentReadModel, CreationSort},
};
use common::{
    messaging::to_envelopes,
    paginate::{Page, SortKey, SortedCursor, SortedRequest},
};
use domain::{
    Actor, Viewer,
    comment::{
        Comment, CommentDeleteFn, CommentError, CommentEvent, CommentId, CommentRepository,
        CommentState, CommentUpdateFn, can_view,
    },
    must_be_admin,
    video::VideoId,
};

use crate::video::VideoMemoryRepository;

pub struct CommentMemoryRepository {
    /// Where the comments are, next to their videos.
    videos: Arc<VideoMemoryRepository>,
}

fn position(_: CreationSort, comment: &CommentView) -> (SortKey, Uuid) {
    (SortKey::Time(comment.created_at), comment.id.as_uuid())
}

impl CommentMemoryRepository {
    pub fn new(videos: Arc<VideoMemoryRepository>) -> Self {
        Self { videos }
    }
}

#[async_trait]
impl CommentRepository for CommentMemoryRepository {
    async fn add(&self, comment: &Comment, events: &[CommentEvent]) -> Result<(), CommentError> {
        let mut state = self.videos.state();
        if !state.videos.contains_key(&comment.video()) {
            return Err(CommentError::VideoUnknown);
        }
        if state.comments.contains_key(&comment.id()) {
            return Err(CommentError::AlreadyExists);
        }
        state.comments.insert(comment.id(), comment.clone());
        state.outbox.extend(to_envelopes(events));
        Ok(())
    }

    async fn update(
        &self,
        id: CommentId,
        actor: &Actor,
        f: CommentUpdateFn<'_>,
    ) -> Result<Comment, CommentError> {
        must_be_admin(actor)?;
        // Holding the lock for the whole update is this backend's transaction.
        let mut state = self.videos.state();
        let found = state.comments.get(&id);
        let mut comment = found.ok_or(CommentError::NotFound)?.clone();
        let events = f(&mut comment)?; // on error the working copy is discarded
        state.comments.insert(id, comment.clone());
        state.outbox.extend(to_envelopes(&events));
        Ok(comment)
    }

    async fn delete(
        &self,
        id: CommentId,
        actor: &Actor,
        f: CommentDeleteFn<'_>,
    ) -> Result<(), CommentError> {
        must_be_admin(actor)?;
        let mut state = self.videos.state();
        let events = f(state.comments.get(&id).ok_or(CommentError::NotFound)?)?;
        state.comments.remove(&id);
        state.outbox.extend(to_envelopes(&events));
        Ok(())
    }
}

#[async_trait]
impl CommentReadModel for CommentMemoryRepository {
    async fn visible_to(
        &self,
        viewer: &Viewer,
        state: Option<CommentState>,
        video: Option<VideoId>,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<CommentView, SortedCursor>, CommentError> {
        let stored = self.videos.state();
        let comments = stored
            .comments
            .values()
            .filter(|comment| can_view(viewer, comment.state()).is_ok())
            .filter(|comment| state.is_none_or(|state| comment.state() == state))
            .filter(|comment| video.is_none_or(|video| comment.video() == video))
            .map(CommentView::from)
            .collect();
        Ok(page.page_of_all(comments, position))
    }

    async fn by_id(&self, id: CommentId, viewer: &Viewer) -> Result<CommentView, CommentError> {
        let state = self.videos.state();
        let comment = state.comments.get(&id).ok_or(CommentError::NotFound)?;
        can_view(viewer, comment.state())?;
        Ok(CommentView::from(comment))
    }
}
