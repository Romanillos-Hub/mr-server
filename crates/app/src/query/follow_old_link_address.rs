use std::sync::Arc;

use super::LinkReadModel;
use domain::link::{LinkError, LinkId};

/// The link an address of the old API was about: `text` is the id it had
/// there.
pub struct FollowOldLinkAddress {
    pub text: String,
}

pub struct FollowOldLinkAddressHandler {
    links_read: Arc<dyn LinkReadModel>,
}

impl FollowOldLinkAddressHandler {
    pub fn new(links_read: Arc<dyn LinkReadModel>) -> Self {
        Self { links_read }
    }

    #[tracing::instrument(name = "query.follow_old_link_address", skip_all, err(level = "debug"))]
    pub async fn handle(&self, q: FollowOldLinkAddress) -> Result<LinkId, LinkError> {
        let id = LinkId::from_old_id(&q.text).ok_or(LinkError::NotFound)?;
        self.links_read.by_id(id).await.map(|link| link.id)
    }
}
