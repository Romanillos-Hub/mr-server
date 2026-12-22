use std::sync::Arc;

use super::LinkReadModel;
use crate::io::LinkView;
use domain::link::{LinkError, LinkId};

pub struct GetLink {
    pub link_id: LinkId,
}

pub struct GetLinkHandler {
    links_read: Arc<dyn LinkReadModel>,
}

impl GetLinkHandler {
    pub fn new(links_read: Arc<dyn LinkReadModel>) -> Self {
        Self { links_read }
    }

    #[tracing::instrument(name = "query.get_link", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: GetLink) -> Result<LinkView, LinkError> {
        self.links_read.by_id(q.link_id).await
    }
}
