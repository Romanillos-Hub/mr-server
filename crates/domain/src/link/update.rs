//! How a `Link` changes. Who may do it is checked by the repository, before
//! it looks for the link.
use time::OffsetDateTime;

use super::{Link, LinkContent, LinkDescription, LinkIcon, LinkKind, LinkName};
use crate::WebAddress;

/// What an edit changes; `None` stays as it is, and `Some(None)` takes the
/// description away.
#[derive(Debug, Clone, Default)]
pub struct LinkChanges {
    pub kind: Option<LinkKind>,
    pub name: Option<LinkName>,
    pub icon: Option<LinkIcon>,
    pub href: Option<WebAddress>,
    pub description: Option<Option<LinkDescription>>,
}

impl Link {
    /// Changing nothing is not an edit: `updated_at` stays.
    pub fn edit(&mut self, changes: LinkChanges, now: OffsetDateTime) {
        let old = self.content.clone();
        let edited = LinkContent {
            kind: changes.kind.unwrap_or(old.kind),
            name: changes.name.unwrap_or(old.name),
            icon: changes.icon.unwrap_or(old.icon),
            href: changes.href.unwrap_or(old.href),
            description: changes.description.unwrap_or(old.description),
        };
        if edited != self.content {
            self.content = edited;
            self.updated_at = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use time::Duration;

    use super::*;
    use crate::{
        Actor, Role, UserId,
        link::{LinkError, LinkId, tests::content},
    };

    #[test]
    fn only_an_admin_adds_one_and_an_edit_keeps_the_rest() {
        let now = OffsetDateTime::now_utc();
        let add = |role| {
            let by = Actor {
                id: UserId::generate(),
                role,
            };
            let blog = content("Blog", "https://ejemplo.org");
            Link::add(LinkId::generate(), &by, blog, now)
        };
        assert!(matches!(add(Role::Member), Err(LinkError::AdminsOnly)));

        let mut link = add(Role::Admin).unwrap();
        link.edit(LinkChanges::default(), now + Duration::HOUR);
        assert_eq!(link.updated_at(), now);
        let description = LinkDescription::optional("De siempre").unwrap();
        let changes = LinkChanges {
            description: Some(description.clone()),
            ..Default::default()
        };
        link.edit(changes, now + Duration::HOUR);
        assert_eq!(link.updated_at(), now + Duration::HOUR);
        let expected = LinkContent {
            description,
            ..content("Blog", "https://ejemplo.org")
        };
        assert_eq!(link.content(), &expected);
    }
}
