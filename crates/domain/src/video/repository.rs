//! How videos are stored: the trait every backend implements (adapter crate),
//! held to one contract suite. Whoever is not an admin gets `AdminsOnly` from
//! every change, before the video is looked for.
use super::{Video, VideoError, VideoEvent, VideoId};
use crate::Actor;

type Changed = Result<Vec<VideoEvent>, VideoError>;

/// Synchronous on purpose, like every closure here: it runs while the
/// database transaction is open, so it must not do I/O.
pub type VideoUpdateFn<'a> = Box<dyn FnOnce(&mut Video) -> Changed + Send + 'a>;
pub type VideoDeleteFn<'a> = Box<dyn FnOnce(&Video) -> Changed + Send + 'a>;

#[async_trait::async_trait]
pub trait VideoRepository: Send + Sync {
    /// `AlreadyExists` if the id is taken, `QrCodeTaken` if the code is.
    async fn add(&self, video: &Video, events: &[VideoEvent]) -> Result<(), VideoError>;

    /// In ONE transaction: lock + load, run `f`, save and append the events.
    /// Answers the video as saved. `QrCodeTaken` as in `add`.
    async fn update(
        &self,
        id: VideoId,
        actor: &Actor,
        f: VideoUpdateFn<'_>,
    ) -> Result<Video, VideoError>;

    /// In ONE transaction: lock + load, run `f`, delete the video AND its
    /// comments, append the events. No comment can be read after it.
    async fn delete(
        &self,
        id: VideoId,
        actor: &Actor,
        f: VideoDeleteFn<'_>,
    ) -> Result<(), VideoError>;
}
