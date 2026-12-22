use std::sync::Arc;

use domain::{
    Actor,
    link::{LinkError, LinkId, LinkRepository},
};

pub struct DeleteLink {
    pub link_id: LinkId,
    pub actor: Actor,
}

pub struct DeleteLinkHandler {
    repo: Arc<dyn LinkRepository>,
}

impl DeleteLinkHandler {
    pub fn new(repo: Arc<dyn LinkRepository>) -> Self {
        Self { repo }
    }

    #[tracing::instrument(name = "command.delete_link", skip_all, err(level = "debug"),
        fields(link_id = %cmd.link_id))]
    pub async fn handle(&self, cmd: DeleteLink) -> Result<(), LinkError> {
        self.repo.delete(cmd.link_id, &cmd.actor).await
    }
}
