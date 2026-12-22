use std::sync::Arc;

use super::{CreationSort, LinkReadModel};
use crate::io::LinkView;
use common::paginate::{Page, SortedCursor, SortedRequest};
use domain::link::LinkError;

pub struct ListLinks {
    pub page: SortedRequest<CreationSort>,
}

pub struct ListLinksHandler {
    links_read: Arc<dyn LinkReadModel>,
}

impl ListLinksHandler {
    pub fn new(links_read: Arc<dyn LinkReadModel>) -> Self {
        Self { links_read }
    }

    #[tracing::instrument(name = "query.list_links", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: ListLinks) -> Result<Page<LinkView, SortedCursor>, LinkError> {
        self.links_read.list(&q.page).await
    }
}
