use std::sync::Arc;

use crate::Clock;
use domain::{
    Actor,
    link::{Link, LinkChanges, LinkError, LinkId, LinkRepository},
};

pub struct EditLink {
    pub link_id: LinkId,
    pub actor: Actor,
    pub changes: LinkChanges,
}

pub struct EditLinkHandler {
    repo: Arc<dyn LinkRepository>,
    clock: Arc<dyn Clock>,
}

impl EditLinkHandler {
    pub fn new(repo: Arc<dyn LinkRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repo, clock }
    }

    #[tracing::instrument(name = "command.edit_link", skip_all, err(level = "debug"),
        fields(link_id = %cmd.link_id))]
    pub async fn handle(&self, cmd: EditLink) -> Result<Link, LinkError> {
        let now = self.clock.now();
        let EditLink {
            link_id,
            actor,
            changes,
        } = cmd;
        let edit = move |link: &mut Link| {
            link.edit(changes, now);
            Ok(())
        };
        self.repo.update(link_id, &actor, Box::new(edit)).await
    }
}
