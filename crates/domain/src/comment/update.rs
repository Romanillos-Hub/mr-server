//! How a `Comment` changes: approved and unapproved, never edited. Who may do
//! it is checked by the repository, before it looks for the comment.
use time::OffsetDateTime;

use super::{
    Comment, CommentApproved, CommentDeleted, CommentEvent, CommentState, CommentUnapproved,
};
use crate::Actor;

impl Comment {
    /// Let everyone read it. Already approved: nothing happens.
    pub fn approve(&mut self, by: &Actor, now: OffsetDateTime) -> Vec<CommentEvent> {
        if self.state == CommentState::Approved {
            return Vec::new();
        }
        self.state = CommentState::Approved;
        self.updated_at = now;
        vec![CommentEvent::Approved(CommentApproved {
            comment_id: self.id,
            video_id: self.video,
            approved_by: by.id,
        })]
    }

    /// Hide it again. Already pending: nothing happens.
    pub fn unapprove(&mut self, by: &Actor, now: OffsetDateTime) -> Vec<CommentEvent> {
        if self.state == CommentState::Pending {
            return Vec::new();
        }
        self.state = CommentState::Pending;
        self.updated_at = now;
        vec![CommentEvent::Unapproved(CommentUnapproved {
            comment_id: self.id,
            video_id: self.video,
            unapproved_by: by.id,
        })]
    }

    /// For good, in any state.
    pub fn delete(&self, by: &Actor) -> Vec<CommentEvent> {
        vec![CommentEvent::Deleted(CommentDeleted {
            comment_id: self.id,
            video_id: self.video,
            deleted_by: by.id,
        })]
    }
}

#[cfg(test)]
mod tests {
    use common::messaging::DomainEvent as _;
    use time::Duration;

    use super::*;
    use crate::{
        Role, UserId,
        comment::{CommentId, CommentName, CommentText},
        video::VideoId,
    };

    // scenario: publicar-o-retirar-un-comentario / Repetir la acción no cambia nada
    #[test]
    fn it_starts_pending_and_repeating_an_action_changes_nothing() {
        let now = OffsetDateTime::now_utc();
        let admin = Actor {
            id: UserId::generate(),
            role: Role::Admin,
        };
        let (mut comment, sent) = Comment::send(
            CommentId::generate(),
            VideoId::generate(),
            CommentName::new("Ada").unwrap(),
            CommentText::new("Aquí lavaba mi abuela").unwrap(),
            now,
        );
        assert_eq!(comment.state(), CommentState::Pending);
        assert_eq!(comment.unapprove(&admin, now + Duration::HOUR), []);
        assert_eq!(comment.updated_at(), now);

        let approved = comment.approve(&admin, now + Duration::HOUR);
        assert_eq!(comment.state(), CommentState::Approved);
        assert_eq!(comment.approve(&admin, now + 2 * Duration::HOUR), []);
        assert_eq!(comment.updated_at(), now + Duration::HOUR);

        let unapproved = comment.unapprove(&admin, now + 2 * Duration::HOUR);
        assert_eq!(comment.state(), CommentState::Pending);

        // Events outlive the comment, so they never hold personal data.
        for event in [sent, approved, unapproved, comment.delete(&admin)].concat() {
            let payload = event.payload().to_string();
            assert!(
                !payload.contains("Ada") && !payload.contains("abuela"),
                "{payload}"
            );
        }
    }
}
