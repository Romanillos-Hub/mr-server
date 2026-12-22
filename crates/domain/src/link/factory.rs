//! The two ways a `Link` comes into existence: added by an admin, or
//! rehydrated from storage.
use time::OffsetDateTime;

use super::{Link, LinkContent, LinkError, LinkId};
use crate::{Actor, must_be_admin};

impl Link {
    pub fn add(
        id: LinkId,
        by: &Actor,
        content: LinkContent,
        now: OffsetDateTime,
    ) -> Result<Self, LinkError> {
        must_be_admin(by)?;
        Ok(Self::rehydrate(id, content, now, now))
    }

    /// Rehydration constructor, for repositories only.
    pub fn rehydrate(
        id: LinkId,
        content: LinkContent,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> Self {
        Self {
            id,
            content,
            created_at,
            updated_at,
        }
    }
}
