use app::{
    command::{ApproveComment, DeleteComment, SendComment, UnapproveComment},
    query::GetComment,
};
use domain::{
    Viewer,
    comment::{CommentError, CommentEvent, CommentId, CommentName, CommentState, CommentText},
};

use crate::memory_application::{MemoryApplication, admin, member};

/// From sent to deleted, with who may do what and the events it leaves.
#[tokio::test]
async fn a_comment_is_sent_reviewed_and_deleted() {
    let m = MemoryApplication::new();
    let video_id = m.add_video("codigo-lavadero").await;
    let comment_id = CommentId::generate();
    let send = SendComment {
        comment_id,
        video_id,
        name: CommentName::new("Ada").unwrap(),
        text: CommentText::new("Hola").unwrap(),
    };
    let command = &m.app.command;
    let made = command.send_comment.handle(send).await.unwrap();
    assert_eq!(made.state(), CommentState::Pending);

    let read = async |viewer| {
        let query = GetComment { comment_id, viewer };
        m.app.query.get_comment.handle(query).await
    };
    let hidden = read(Viewer::Anonymous).await;
    assert!(matches!(hidden, Err(CommentError::NotFound)));
    let approve = async |actor| {
        let cmd = ApproveComment { comment_id, actor };
        command.approve_comment.handle(cmd).await
    };
    let refused = approve(member()).await;
    assert!(matches!(refused, Err(CommentError::AdminsOnly)));
    approve(admin()).await.unwrap();
    assert_eq!(read(Viewer::Anonymous).await.unwrap().name, "Ada");

    let actor = admin();
    let cmd = UnapproveComment { comment_id, actor };
    let pending = command.unapprove_comment.handle(cmd).await.unwrap();
    assert_eq!(pending.state(), CommentState::Pending);
    let cmd = DeleteComment { comment_id, actor };
    command.delete_comment.handle(cmd).await.unwrap();
    let gone = read(actor.into()).await;
    assert!(matches!(gone, Err(CommentError::NotFound)));

    let names: Vec<_> = m.videos.outbox().into_iter().map(|e| e.name).collect();
    let expected = [
        CommentEvent::SENT,
        CommentEvent::APPROVED,
        CommentEvent::UNAPPROVED,
        CommentEvent::DELETED,
    ];
    assert_eq!(names[1..], expected, "after the video's own");
}
