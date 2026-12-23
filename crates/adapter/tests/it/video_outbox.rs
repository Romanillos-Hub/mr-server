//! The outbox path end to end on the real database: a video's events are
//! stored with the change, the dispatcher delivers them to a handler, and a
//! delivered event is not delivered again. Nothing in the server reacts to
//! an event yet, so the handler is the test's own.
//!
//! libSQL shares one database across tests, so the handler counts only its
//! own video's events and has a fresh name (a fresh delivery history) per run.
use std::sync::{Arc, Mutex};

use adapter::video::VideoLibsqlRepository;
use common::{
    messaging::{Envelope, EventHandler, HandlerError, RetryPolicy},
    outbox::{OutboxLibsqlStore, dispatch_pending},
};
use domain::{
    Actor, Role, UserId, WebAddress,
    video::{
        Latitude, Longitude, Position, Video, VideoChanges, VideoContent, VideoDescription,
        VideoEvent, VideoId, VideoLinks, VideoRepository, VideoTitle,
    },
};
use time::OffsetDateTime;
use uuid::Uuid;

/// The names of the events delivered about one video.
struct OwnVideo {
    name: &'static str,
    video: String,
    delivered: Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl EventHandler for OwnVideo {
    fn name(&self) -> &'static str {
        self.name
    }
    fn events(&self) -> &'static [&'static str] {
        &[VideoEvent::ADDED, VideoEvent::EDITED, VideoEvent::DELETED]
    }
    async fn handle(&self, envelope: &Envelope) -> Result<(), HandlerError> {
        if envelope.payload["video_id"] == self.video.as_str() {
            self.delivered.lock().unwrap().push(envelope.name.clone());
        }
        Ok(())
    }
}

#[tokio::test]
async fn libsql_video_events_reach_the_handler_once() {
    let Ok(url) = std::env::var("LIBSQL_TEST_URL") else {
        eprintln!("LIBSQL_TEST_URL not set: skipping libSQL outbox test");
        return;
    };
    let token = std::env::var("LIBSQL_TEST_AUTH_TOKEN").ok();
    let db = common::db::connect_libsql(&url, token.as_deref(), true)
        .await
        .unwrap();
    let videos = VideoLibsqlRepository::new(db.clone(), Arc::default());
    let outbox = OutboxLibsqlStore(db);

    let admin = Actor {
        id: UserId::generate(),
        role: Role::Admin,
    };
    let address = || WebAddress::new("https://ejemplo.org").unwrap();
    let content = VideoContent {
        title: VideoTitle::new("Lavadero").unwrap(),
        description: VideoDescription::new("Aquí se lavaba.").unwrap(),
        image_url: address(),
        video_url: address(),
        position: Position {
            latitude: Latitude::new(41.25).unwrap(),
            longitude: Longitude::new(-2.59).unwrap(),
        },
        download_url: address(),
        post_url: address(),
        qr_code: None,
        links: VideoLinks::default(),
    };
    let id = VideoId::generate();
    let now = OffsetDateTime::now_utc();
    let (video, events) = Video::add(id, &admin, content, now).unwrap();
    videos.add(&video, &events).await.unwrap();
    let changes = VideoChanges {
        title: Some(VideoTitle::new("Fuente").unwrap()),
        ..Default::default()
    };
    let edit = Box::new(move |video: &mut Video| Ok(video.edit(&admin, changes, now)));
    videos.update(id, &admin, edit).await.unwrap();
    let delete = Box::new(move |video: &Video| Ok(video.delete(&admin)));
    videos.delete(id, &admin, delete).await.unwrap();

    let handler = OwnVideo {
        name: Box::leak(format!("test.own_video_{}", Uuid::now_v7().simple()).into_boxed_str()),
        video: id.to_string(),
        delivered: Mutex::default(),
    };
    let policy = RetryPolicy::default();
    let expected = [VideoEvent::ADDED, VideoEvent::EDITED, VideoEvent::DELETED];
    for _ in 0..2 {
        dispatch_pending(&outbox, &handler, &policy).await.unwrap();
        assert_eq!(*handler.delivered.lock().unwrap(), expected);
    }
}
