//! How links are stored: the trait every backend implements (adapter crate),
//! held to one contract suite. Whoever is not an admin gets `AdminsOnly` from
//! every change, before the link is looked for.
use super::{Link, LinkError, LinkId};
use crate::Actor;

/// Synchronous on purpose: it runs while the database transaction is open.
pub type LinkUpdateFn<'a> = Box<dyn FnOnce(&mut Link) -> Result<(), LinkError> + Send + 'a>;

#[async_trait::async_trait]
pub trait LinkRepository: Send + Sync {
    /// `AlreadyExists` if the id is taken.
    async fn add(&self, link: &Link) -> Result<(), LinkError>;

    /// In ONE transaction: lock + load, run `f`, save. Answers it as saved.
    async fn update(
        &self,
        id: LinkId,
        actor: &Actor,
        f: LinkUpdateFn<'_>,
    ) -> Result<Link, LinkError>;

    async fn delete(&self, id: LinkId, actor: &Actor) -> Result<(), LinkError>;
}
