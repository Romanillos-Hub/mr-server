use std::sync::Arc;

use crate::Clock;
use domain::{
    Actor,
    link::{Link, LinkContent, LinkError, LinkId, LinkRepository},
};

pub struct AddLink {
    pub link_id: LinkId,
    pub actor: Actor,
    pub content: LinkContent,
}

pub struct AddLinkHandler {
    repo: Arc<dyn LinkRepository>,
    clock: Arc<dyn Clock>,
}

impl AddLinkHandler {
    pub fn new(repo: Arc<dyn LinkRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.add_link", skip_all, err(level = "debug"),
        fields(link_id = %cmd.link_id))]
    pub async fn handle(&self, cmd: AddLink) -> Result<Link, LinkError> {
        let link = Link::add(cmd.link_id, &cmd.actor, cmd.content, self.clock.now())?;
        self.repo.add(&link).await?;
        Ok(link)
    }
}
