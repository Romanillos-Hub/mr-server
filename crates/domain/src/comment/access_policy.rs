//! Who may read a comment. Queries apply the same rule in SQL.
use super::{CommentError, CommentState};
use crate::Viewer;

/// To anyone but an admin, a pending comment is one that does not exist.
pub fn can_view(viewer: &Viewer, state: CommentState) -> Result<(), CommentError> {
    if state == CommentState::Approved || viewer.is_admin() {
        Ok(())
    } else {
        Err(CommentError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Actor, Role, UserId};

    #[test]
    fn a_pending_comment_exists_only_for_an_admin() {
        let signed_in = |role| {
            Viewer::SignedIn(Actor {
                id: UserId::generate(),
                role,
            })
        };
        for (viewer, sees_pending) in [
            (Viewer::Anonymous, false),
            (signed_in(Role::Member), false),
            (signed_in(Role::Admin), true),
        ] {
            assert!(can_view(&viewer, CommentState::Approved).is_ok());
            let pending = can_view(&viewer, CommentState::Pending);
            assert_eq!(pending.is_ok(), sees_pending, "{viewer:?}");
            assert!(matches!(pending, Ok(()) | Err(CommentError::NotFound)));
        }
    }
}
