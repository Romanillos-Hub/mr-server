//! In-memory repository and read model: the fake of component tests, held to
//! the same contract suite as the SQL ones.
use std::{collections::HashMap, sync::Mutex};

use async_trait::async_trait;
use uuid::Uuid;

use app::{
    io::LinkView,
    query::{CreationSort, LinkReadModel},
};
use common::paginate::{Page, SortKey, SortedCursor, SortedRequest};
use domain::{
    Actor,
    link::{Link, LinkError, LinkId, LinkRepository, LinkUpdateFn},
    must_be_admin,
};

#[derive(Default)]
pub struct LinkMemoryRepository {
    links: Mutex<HashMap<LinkId, Link>>,
}

fn position(_: CreationSort, link: &LinkView) -> (SortKey, Uuid) {
    (SortKey::Time(link.created_at), link.id.as_uuid())
}

#[async_trait]
impl LinkRepository for LinkMemoryRepository {
    async fn add(&self, link: &Link) -> Result<(), LinkError> {
        let mut links = self.links.lock().unwrap();
        if links.contains_key(&link.id()) {
            return Err(LinkError::AlreadyExists);
        }
        links.insert(link.id(), link.clone());
        Ok(())
    }

    async fn update(
        &self,
        id: LinkId,
        actor: &Actor,
        f: LinkUpdateFn<'_>,
    ) -> Result<Link, LinkError> {
        must_be_admin(actor)?;
        // Holding the lock for the whole update is this backend's transaction.
        let mut links = self.links.lock().unwrap();
        let mut link = links.get(&id).ok_or(LinkError::NotFound)?.clone();
        f(&mut link)?; // on error the working copy is discarded
        links.insert(id, link.clone());
        Ok(link)
    }

    async fn delete(&self, id: LinkId, actor: &Actor) -> Result<(), LinkError> {
        must_be_admin(actor)?;
        let removed = self.links.lock().unwrap().remove(&id);
        removed.map(|_| ()).ok_or(LinkError::NotFound)
    }
}

#[async_trait]
impl LinkReadModel for LinkMemoryRepository {
    async fn list(
        &self,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<LinkView, SortedCursor>, LinkError> {
        let links = self.links.lock().unwrap();
        let links = links.values().map(LinkView::from).collect();
        Ok(page.page_of_all(links, position))
    }

    async fn by_id(&self, id: LinkId) -> Result<LinkView, LinkError> {
        let links = self.links.lock().unwrap();
        links
            .get(&id)
            .map(LinkView::from)
            .ok_or(LinkError::NotFound)
    }
}
