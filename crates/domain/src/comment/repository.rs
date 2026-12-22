//! How comments are stored: the trait every backend implements (adapter
//! crate), held to one contract suite. Whoever is not an admin gets
//! `AdminsOnly` from every change, before the comment is looked for: the
//! answer never tells that a pending one exists.
use super::{Comment, CommentError, CommentEvent, CommentId};
use crate::Actor;

type Changed = Result<Vec<CommentEvent>, CommentError>;

/// Synchronous on purpose, like every closure here: it runs while the
/// database transaction is open, so it must not do I/O.
pub type CommentUpdateFn<'a> = Box<dyn FnOnce(&mut Comment) -> Changed + Send + 'a>;
pub type CommentDeleteFn<'a> = Box<dyn FnOnce(&Comment) -> Changed + Send + 'a>;

#[async_trait::async_trait]
pub trait CommentRepository: Send + Sync {
    /// `VideoUnknown` if its video does not exist (any more), `AlreadyExists`
    /// if the id is taken.
    async fn add(&self, comment: &Comment, events: &[CommentEvent]) -> Result<(), CommentError>;

    /// In ONE transaction: lock + load, run `f`, save and append the events.
    /// Answers the comment as saved.
    async fn update(
        &self,
        id: CommentId,
        actor: &Actor,
        f: CommentUpdateFn<'_>,
    ) -> Result<Comment, CommentError>;

    async fn delete(
        &self,
        id: CommentId,
        actor: &Actor,
        f: CommentDeleteFn<'_>,
    ) -> Result<(), CommentError>;
}
