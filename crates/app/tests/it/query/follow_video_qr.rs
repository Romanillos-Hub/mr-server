use app::{command::DeleteVideo, query::FollowVideoQr};

use crate::memory_application::{MemoryApplication, POST, admin};

#[tokio::test]
async fn a_panel_always_leads_somewhere() {
    let m = MemoryApplication::new();
    let video_id = m.add_video("codigo-lavadero").await;
    let follow = async |code: &str| {
        let query = FollowVideoQr {
            code: code.to_owned(),
        };
        m.app.query.follow_video_qr.handle(query).await.unwrap()
    };
    assert_eq!(follow("codigo-lavadero").await, POST);
    for unknown in ["", "no-existe", "no/es un código"] {
        assert_eq!(follow(unknown).await, "https://blog.romanillos.net");
    }
    let actor = admin();
    let cmd = DeleteVideo { video_id, actor };
    m.app.command.delete_video.handle(cmd).await.unwrap();
    assert_eq!(
        follow("codigo-lavadero").await,
        "https://blog.romanillos.net"
    );
}
