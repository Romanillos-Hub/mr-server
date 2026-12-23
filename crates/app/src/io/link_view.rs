use domain::link::{Link, LinkId};
use time::OffsetDateTime;

use super::LinkContentView;

/// A general link as the queries return it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkView {
    pub id: LinkId,
    pub content: LinkContentView,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl From<&Link> for LinkView {
    fn from(link: &Link) -> Self {
        Self {
            id: link.id(),
            content: link.content().into(),
            created_at: link.created_at(),
            updated_at: link.updated_at(),
        }
    }
}
