//! What everyone may see and only whoever runs the installation may change.
use crate::{Actor, Role};

/// Each aggregate turns it into its own error, with the slug `admins-only`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdminsOnly;

/// Repositories call it before they look for anything: a person who may not
/// change a thing is told so, and not whether it exists.
pub fn must_be_admin(actor: &Actor) -> Result<(), AdminsOnly> {
    if actor.role == Role::Admin {
        Ok(())
    } else {
        Err(AdminsOnly)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::UserId;

    #[test]
    fn only_an_admin_passes() {
        let person = |role| Actor {
            id: UserId::generate(),
            role,
        };
        assert_eq!(must_be_admin(&person(Role::Admin)), Ok(()));
        assert_eq!(must_be_admin(&person(Role::Member)), Err(AdminsOnly));
    }
}
