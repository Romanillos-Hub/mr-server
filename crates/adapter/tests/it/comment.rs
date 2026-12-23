//! One contract suite for the comment repository and read model, run against
//! every implementation: see `video.rs`. The libSQL database is shared by
//! every test, so assertions look only at the test's own videos.
use std::sync::Arc;

use adapter::{
    comment::{CommentLibsqlRepository, CommentMemoryRepository},
    video::{VideoLibsqlRepository, VideoMemoryRepository},
};
use app::{
    io::CommentView,
    query::{CommentReadModel, CreationSort},
};
use common::{
    clock::truncate_to_micros,
    paginate::{Sort, SortedRequest},
};
use domain::{
    Actor, Role, UserId, Viewer, WebAddress,
    comment::{
        Comment, CommentError, CommentEvent, CommentId, CommentName, CommentRepository,
        CommentState, CommentText, CommentUpdateFn,
    },
    video::{
        Latitude, Longitude, Position, Video, VideoContent, VideoDescription, VideoId, VideoLinks,
        VideoRepository, VideoTitle,
    },
};
use time::{Duration, OffsetDateTime};
use tokio::sync::Notify;

/// Where a backend's outbox can be read from.
enum Outbox {
    Memory(Arc<VideoMemoryRepository>),
    Libsql(Arc<::libsql::Database>),
}

impl Outbox {
    async fn events_for(&self, comment: CommentId) -> Vec<String> {
        let id = comment.to_string();
        match self {
            Self::Memory(m) => m
                .outbox()
                .into_iter()
                .filter(|e| {
                    e.payload["comment_id"] == id.as_str() && e.name.starts_with("comments.")
                })
                .map(|e| e.name)
                .collect(),
            Self::Libsql(db) => {
                let conn = db.connect().unwrap();
                let sql = "SELECT name FROM outbox WHERE json_extract(payload, '$.comment_id') = ?1
                               AND name LIKE 'comments.%' ORDER BY seq";
                let mut rows = conn.query(sql, [id]).await.unwrap();
                let mut names = Vec::new();
                while let Some(row) = rows.next().await.unwrap() {
                    names.push(row.get(0).unwrap());
                }
                names
            }
        }
    }
}

struct Backend {
    repo: Arc<dyn CommentRepository>,
    read: Arc<dyn CommentReadModel>,
    videos: Arc<dyn VideoRepository>,
    outbox: Outbox,
}

async fn memory() -> Option<Backend> {
    let videos = Arc::new(VideoMemoryRepository::default());
    let comments = Arc::new(CommentMemoryRepository::new(videos.clone()));
    Some(Backend {
        repo: comments.clone(),
        read: comments,
        videos: videos.clone(),
        outbox: Outbox::Memory(videos),
    })
}

async fn libsql() -> Option<Backend> {
    let db = database().await?;
    let wake = Arc::new(Notify::new());
    let comments = Arc::new(CommentLibsqlRepository::new(db.clone(), wake.clone()));
    Some(Backend {
        repo: comments.clone(),
        read: comments,
        videos: Arc::new(VideoLibsqlRepository::new(db.clone(), wake)),
        outbox: Outbox::Libsql(db),
    })
}

/// libSQL cases run only when `LIBSQL_TEST_URL` is set; `just test` does.
async fn database() -> Option<Arc<::libsql::Database>> {
    let Ok(url) = std::env::var("LIBSQL_TEST_URL") else {
        eprintln!("LIBSQL_TEST_URL not set: skipping libSQL contract test");
        return None;
    };
    let token = std::env::var("LIBSQL_TEST_AUTH_TOKEN").ok();
    let db = common::db::connect_libsql(&url, token.as_deref(), true).await;
    Some(db.unwrap())
}

fn person(role: Role) -> Actor {
    Actor {
        id: UserId::generate(),
        role,
    }
}

fn t0() -> OffsetDateTime {
    truncate_to_micros(OffsetDateTime::now_utc())
}

async fn new_video(b: &Backend) -> VideoId {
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
    let admin = person(Role::Admin);
    let (video, events) = Video::add(VideoId::generate(), &admin, content, t0()).unwrap();
    b.videos.add(&video, &events).await.unwrap();
    video.id()
}

fn new_comment(video: VideoId, at: OffsetDateTime) -> (Comment, Vec<CommentEvent>) {
    Comment::send(
        CommentId::generate(),
        video,
        CommentName::new("Ada").unwrap(),
        CommentText::new("Aquí lavaba mi abuela\n<b>ñ</b>").unwrap(),
        at,
    )
}

async fn sent(b: &Backend, video: VideoId, at: OffsetDateTime) -> Comment {
    let (comment, events) = new_comment(video, at);
    b.repo.add(&comment, &events).await.unwrap();
    comment
}

fn approve(by: Actor, at: OffsetDateTime) -> CommentUpdateFn<'static> {
    Box::new(move |comment| Ok(comment.approve(&by, at)))
}

async fn delete(b: &Backend, by: Actor, id: CommentId) -> Result<(), CommentError> {
    let f = Box::new(move |comment: &Comment| Ok(comment.delete(&by)));
    b.repo.delete(id, &by, f).await
}

fn admin() -> Viewer {
    Viewer::SignedIn(person(Role::Admin))
}

/// Everyone who is not an admin.
fn public() -> [Viewer; 2] {
    [Viewer::Anonymous, Viewer::SignedIn(person(Role::Member))]
}

/// What `viewer` finds about `video`, `limit` at a time.
async fn list(
    b: &Backend,
    viewer: &Viewer,
    state: Option<CommentState>,
    video: VideoId,
    sort: &str,
) -> Vec<CommentId> {
    let sort: Sort<CreationSort> = sort.parse().unwrap();
    let (mut ids, mut after) = (Vec::new(), None);
    loop {
        let request = SortedRequest::new(Some(2), sort, after).unwrap();
        let page = b
            .read
            .visible_to(viewer, state, Some(video), &request)
            .await;
        let page = page.unwrap();
        ids.extend(page.items.iter().map(|comment| comment.id));
        after = page.next;
        if after.is_none() {
            return ids;
        }
    }
}

async fn every_field_is_read_as_it_was_sent(b: Backend) {
    let video = new_video(&b).await;
    let comment = sent(&b, video, t0()).await;
    let read = b.read.by_id(comment.id(), &admin()).await.unwrap();
    assert_eq!(read, CommentView::from(&comment));
    let (twin, events) = (comment.clone(), vec![]);
    let twin = b.repo.add(&twin, &events).await;
    assert!(matches!(twin, Err(CommentError::AlreadyExists)));

    let (orphan, events) = new_comment(VideoId::generate(), t0());
    let refused = b.repo.add(&orphan, &events).await;
    assert!(matches!(refused, Err(CommentError::VideoUnknown)));
    let none: [&str; 0] = [];
    assert_eq!(b.outbox.events_for(orphan.id()).await, none);
    let events = b.outbox.events_for(comment.id()).await;
    assert_eq!(events, [CommentEvent::SENT]);
}

/// The rule that matters most, in the list and by id, with every filter.
async fn a_pending_comment_exists_only_for_an_admin(b: Backend) {
    let video = new_video(&b).await;
    let at = t0();
    let ada = sent(&b, video, at).await.id();
    let noa = sent(&b, video, at + Duration::SECOND).await.id();
    let by = person(Role::Admin);
    b.repo.update(ada, &by, approve(by, t0())).await.unwrap();

    let (pending, approved) = (Some(CommentState::Pending), Some(CommentState::Approved));
    for sort in ["createdAt", "-createdAt"] {
        for viewer in public() {
            assert_eq!(list(&b, &viewer, None, video, sort).await, [ada]);
            assert_eq!(list(&b, &viewer, approved, video, sort).await, [ada]);
            assert_eq!(list(&b, &viewer, pending, video, sort).await, []);
        }
        assert_eq!(list(&b, &admin(), pending, video, sort).await, [noa]);
        assert_eq!(list(&b, &admin(), approved, video, sort).await, [ada]);
    }
    assert_eq!(
        list(&b, &admin(), None, video, "createdAt").await,
        [ada, noa]
    );

    // Every video's: other tests' comments may be there too, all approved.
    let newest: Sort<CreationSort> = "-createdAt".parse().unwrap();
    let request = SortedRequest::new(Some(200), newest, None).unwrap();
    for viewer in public() {
        let page = b
            .read
            .visible_to(&viewer, None, None, &request)
            .await
            .unwrap();
        let states = page.items.iter().map(|comment| comment.state);
        assert!(states.into_iter().all(|s| s == CommentState::Approved));

        b.read.by_id(ada, &viewer).await.unwrap();
        let hidden = b.read.by_id(noa, &viewer).await;
        assert!(matches!(hidden, Err(CommentError::NotFound)));
    }
}

async fn only_an_admin_changes_one_and_a_missing_one_is_not_found(b: Backend) {
    let video = new_video(&b).await;
    let comment = sent(&b, video, t0()).await.id();
    let missing = CommentId::generate();
    let (member, by) = (person(Role::Member), person(Role::Admin));
    for id in [comment, missing] {
        let update = b.repo.update(id, &member, approve(member, t0())).await;
        assert!(matches!(update, Err(CommentError::AdminsOnly)));
        let deleted = delete(&b, member, id).await;
        assert!(matches!(deleted, Err(CommentError::AdminsOnly)));
    }
    delete(&b, by, comment).await.unwrap();
    for id in [comment, missing] {
        let update = b.repo.update(id, &by, approve(by, t0())).await;
        assert!(matches!(update, Err(CommentError::NotFound)));
        let deleted = delete(&b, by, id).await;
        assert!(matches!(deleted, Err(CommentError::NotFound)));
        let read = b.read.by_id(id, &admin()).await;
        assert!(matches!(read, Err(CommentError::NotFound)));
    }
    let events = b.outbox.events_for(comment).await;
    assert_eq!(events, [CommentEvent::SENT, CommentEvent::DELETED]);
}

async fn the_pages_follow_one_another_both_ways(b: Backend) {
    let (video, at) = (new_video(&b).await, t0());
    let mut expected = Vec::new();
    for n in 0..6 {
        let when = at + Duration::microseconds(n / 3);
        expected.push((when, sent(&b, video, when).await.id()));
    }
    expected.sort_unstable();
    let mut expected: Vec<CommentId> = expected.into_iter().map(|(_, id)| id).collect();
    for sort in ["createdAt", "-createdAt"] {
        assert_eq!(list(&b, &admin(), None, video, sort).await, expected);
        expected.reverse();
    }
}

async fn deleting_a_video_deletes_its_comments(b: Backend) {
    let (video, other) = (new_video(&b).await, new_video(&b).await);
    let gone = sent(&b, video, t0()).await.id();
    let kept = sent(&b, other, t0()).await.id();
    let by = person(Role::Admin);
    let f = Box::new(move |video: &Video| Ok(video.delete(&by)));
    b.videos.delete(video, &by, f).await.unwrap();

    let read = b.read.by_id(gone, &admin()).await;
    assert!(matches!(read, Err(CommentError::NotFound)));
    assert_eq!(list(&b, &admin(), None, video, "createdAt").await, []);
    assert_eq!(list(&b, &admin(), None, other, "createdAt").await, [kept]);
}

/// Ten approvals at once: one does it, and there is one event.
async fn approving_at_once_happens_once(b: Backend) {
    let comment = sent(&b, new_video(&b).await, t0()).await.id();
    let start = Arc::new(tokio::sync::Barrier::new(10));
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..10 {
        let (repo, start) = (b.repo.clone(), start.clone());
        tasks.spawn(async move {
            let by = person(Role::Admin);
            start.wait().await;
            repo.update(comment, &by, approve(by, t0())).await
        });
    }
    for result in tasks.join_all().await {
        assert_eq!(result.unwrap().state(), CommentState::Approved);
    }
    let events = b.outbox.events_for(comment).await;
    assert_eq!(events, [CommentEvent::SENT, CommentEvent::APPROVED]);
}

macro_rules! contract_suite {
    ($($case:ident),+ $(,)?) => {
        contract_suite!(@ memory: $($case),+);
        contract_suite!(@ libsql: $($case),+);
    };
    (@ $backend:ident: $($case:ident),+) => {
        mod $backend {
            $(
                #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
                async fn $case() {
                    if let Some(backend) = super::$backend().await {
                        super::$case(backend).await;
                    }
                }
            )+
        }
    };
}

contract_suite!(
    every_field_is_read_as_it_was_sent,
    a_pending_comment_exists_only_for_an_admin,
    only_an_admin_changes_one_and_a_missing_one_is_not_found,
    the_pages_follow_one_another_both_ways,
    deleting_a_video_deletes_its_comments,
    approving_at_once_happens_once,
);
