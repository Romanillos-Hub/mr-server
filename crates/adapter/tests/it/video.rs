//! One contract suite for the video repository and read model, run against
//! every implementation (memory, libSQL). libSQL cases run only when
//! `LIBSQL_TEST_URL` is set (plus `LIBSQL_TEST_AUTH_TOKEN` for a server that
//! wants one); `just test` sets it. That database is shared by every test, so
//! assertions look only at the test's own ids, never at counts of the table.
use std::sync::Arc;

use adapter::video::{VideoLibsqlRepository, VideoMemoryRepository};
use app::{
    io::VideoView,
    query::{CreationSort, VideoReadModel},
};
use common::{
    clock::truncate_to_micros,
    paginate::{Sort, SortedCursor, SortedRequest},
};
use domain::{
    Actor, Role, UserId, WebAddress,
    link::{LinkContent, LinkDescription, LinkIcon, LinkKind, LinkName},
    video::{
        Latitude, Longitude, Position, QrCode, Video, VideoChanges, VideoContent, VideoDescription,
        VideoError, VideoEvent, VideoId, VideoLinks, VideoRepository, VideoTitle, VideoUpdateFn,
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
    async fn events_for(&self, video: VideoId) -> Vec<String> {
        let id = video.to_string();
        match self {
            Self::Memory(m) => m
                .outbox()
                .into_iter()
                .filter(|e| e.payload["video_id"] == id.as_str() && e.name.starts_with("videos."))
                .map(|e| e.name)
                .collect(),
            Self::Libsql(db) => {
                let conn = db.connect().unwrap();
                let sql = "SELECT name FROM outbox WHERE json_extract(payload, '$.video_id') = ?1
                               AND name LIKE 'videos.%' ORDER BY seq";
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
    repo: Arc<dyn VideoRepository>,
    read: Arc<dyn VideoReadModel>,
    outbox: Outbox,
}

async fn memory() -> Option<Backend> {
    let videos = Arc::new(VideoMemoryRepository::default());
    Some(Backend {
        repo: videos.clone(),
        read: videos.clone(),
        outbox: Outbox::Memory(videos),
    })
}

async fn libsql() -> Option<Backend> {
    let db = database().await?;
    let videos = Arc::new(VideoLibsqlRepository::new(
        db.clone(),
        Arc::new(Notify::new()),
    ));
    Some(Backend {
        repo: videos.clone(),
        read: videos,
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

/// One nobody else has: the database is shared.
fn new_code() -> QrCode {
    QrCode::new(&VideoId::generate().to_string()).unwrap()
}

fn link(name: &str, description: &str) -> LinkContent {
    LinkContent {
        kind: LinkKind::new("video").unwrap(),
        name: LinkName::new(name).unwrap(),
        icon: LinkIcon::new("video").unwrap(),
        href: WebAddress::new(&format!("https://ejemplo.org/{name}")).unwrap(),
        description: LinkDescription::optional(description).unwrap(),
    }
}

fn content(title: &str, qr_code: Option<QrCode>) -> VideoContent {
    let address = |path: &str| WebAddress::new(&format!("https://ejemplo.org/{path}")).unwrap();
    VideoContent {
        title: VideoTitle::new(title).unwrap(),
        description: VideoDescription::new("Con ñ, «comillas» y\nun salto").unwrap(),
        image_url: address("imagen"),
        video_url: address("video"),
        position: Position {
            // One whole number: a database may give it back as an integer.
            latitude: Latitude::new(41.0).unwrap(),
            longitude: Longitude::new(-2.596_778_6).unwrap(),
        },
        download_url: address("descarga"),
        post_url: address("entrada"),
        qr_code,
        links: VideoLinks::new(vec![link("romance", "La \"loba\""), link("canciones", "")])
            .unwrap(),
    }
}

async fn added(b: &Backend, qr_code: Option<QrCode>, at: OffsetDateTime) -> Video {
    let admin = person(Role::Admin);
    let content = content("Lavadero", qr_code);
    let (video, events) = Video::add(VideoId::generate(), &admin, content, at).unwrap();
    b.repo.add(&video, &events).await.unwrap();
    video
}

fn edit(by: Actor, changes: VideoChanges, at: OffsetDateTime) -> VideoUpdateFn<'static> {
    Box::new(move |video| Ok(video.edit(&by, changes, at)))
}

fn code_change(code: QrCode) -> VideoChanges {
    VideoChanges {
        qr_code: Some(Some(code)),
        ..Default::default()
    }
}

/// The whole list, `limit` at a time, only the ids in `own`.
async fn walk(b: &Backend, sort: &str, limit: u32, own: &[VideoId]) -> Vec<VideoId> {
    let sort: Sort<CreationSort> = sort.parse().unwrap();
    let (mut ids, mut after) = (Vec::new(), None::<SortedCursor>);
    loop {
        let request = SortedRequest::new(Some(limit), sort, after).unwrap();
        let page = b.read.list(&request).await.unwrap();
        ids.extend(page.items.iter().map(|video| video.id));
        let Some(next) = page.next else { break };
        after = Some(next.to_string().parse().unwrap());
    }
    ids.retain(|id| own.contains(id));
    ids
}

async fn every_field_is_read_as_it_was_added(b: Backend) {
    let code = new_code();
    let video = added(&b, Some(code.clone()), t0()).await;
    let expected = VideoView::from(&video);
    assert_eq!(b.read.by_id(video.id()).await.unwrap(), expected);
    let by_code = b.read.by_qr_code(&code).await.unwrap();
    assert_eq!(by_code, Some(expected.clone()));
    let ids = [video.id(), VideoId::generate()];
    assert_eq!(b.read.by_ids(&ids).await.unwrap(), [expected]);
    assert_eq!(b.read.by_ids(&[]).await.unwrap(), []);
    assert_eq!(b.read.by_qr_code(&new_code()).await.unwrap(), None);
    let events = b.outbox.events_for(video.id()).await;
    assert_eq!(events, [VideoEvent::ADDED]);
}

async fn an_id_and_a_code_are_used_once(b: Backend) {
    let code = new_code();
    let first = added(&b, Some(code.clone()), t0()).await;
    let second = added(&b, None, t0()).await;
    added(&b, None, t0()).await; // any number without one

    let admin = person(Role::Admin);
    let add = async |id, code| {
        let (twin, events) = Video::add(id, &admin, content("Otro", code), t0()).unwrap();
        b.repo.add(&twin, &events).await
    };
    let same_id = add(first.id(), None).await;
    assert!(matches!(same_id, Err(VideoError::AlreadyExists)));
    let events = b.outbox.events_for(first.id()).await;
    assert_eq!(events, [VideoEvent::ADDED], "nothing for the refused one");
    let refused = VideoId::generate();
    let same_code = add(refused, Some(code.clone())).await;
    assert!(matches!(same_code, Err(VideoError::QrCodeTaken)));
    let none: [&str; 0] = [];
    assert_eq!(b.outbox.events_for(refused).await, none);

    let change = code_change(code.clone());
    let update = b
        .repo
        .update(second.id(), &admin, edit(admin, change, t0()));
    assert!(matches!(update.await, Err(VideoError::QrCodeTaken)));
    let kept = b.read.by_id(second.id()).await.unwrap();
    assert_eq!(kept, VideoView::from(&second));
    // Its own is not taken.
    let title = VideoChanges {
        title: Some(VideoTitle::new("Nuevo").unwrap()),
        ..code_change(code)
    };
    let update = b.repo.update(first.id(), &admin, edit(admin, title, t0()));
    update.await.unwrap();
}

async fn an_update_saves_every_field_and_its_event(b: Backend) {
    let at = t0();
    let video = added(&b, Some(new_code()), at).await;
    let admin = person(Role::Admin);
    let address = |path: &str| Some(WebAddress::new(&format!("https://otro.org/{path}")).unwrap());
    let changes = VideoChanges {
        title: Some(VideoTitle::new("Fuente").unwrap()),
        description: Some(VideoDescription::new("Otra").unwrap()),
        image_url: address("1"),
        video_url: address("2"),
        position: Some(Position {
            latitude: Latitude::new(-90.0).unwrap(),
            longitude: Longitude::new(180.0).unwrap(),
        }),
        download_url: address("3"),
        post_url: address("4"),
        qr_code: Some(None),
        links: Some(VideoLinks::default()),
    };
    let later = at + Duration::SECOND;
    let update = b
        .repo
        .update(video.id(), &admin, edit(admin, changes, later));
    let saved = VideoView::from(&update.await.unwrap());
    assert_eq!(b.read.by_id(video.id()).await.unwrap(), saved);
    assert_eq!((saved.created_at, saved.updated_at), (at, later));
    assert_eq!((saved.title.as_str(), saved.qr_code), ("Fuente", None));

    let failing: VideoUpdateFn<'_> = Box::new(|video| {
        video.edit(&admin, code_change(new_code()), t0());
        Err(VideoError::TitleRequired)
    });
    let failed = b.repo.update(video.id(), &admin, failing).await;
    assert!(matches!(failed, Err(VideoError::TitleRequired)));
    assert_eq!(b.read.by_id(video.id()).await.unwrap().qr_code, None);
    let events = b.outbox.events_for(video.id()).await;
    assert_eq!(events, [VideoEvent::ADDED, VideoEvent::EDITED]);
}

async fn only_an_admin_changes_one_and_a_missing_one_is_not_found(b: Backend) {
    let video = added(&b, None, t0()).await;
    let missing = VideoId::generate();
    for id in [video.id(), missing] {
        let by = person(Role::Member);
        let nothing = edit(by, VideoChanges::default(), t0());
        let update = b.repo.update(id, &by, nothing).await;
        assert!(matches!(update, Err(VideoError::AdminsOnly)));
        let delete = b.repo.delete(id, &by, Box::new(|_| Ok(vec![]))).await;
        assert!(matches!(delete, Err(VideoError::AdminsOnly)));
    }
    let admin = person(Role::Admin);
    let delete = async |id| {
        let f = Box::new(move |video: &Video| Ok(video.delete(&admin)));
        b.repo.delete(id, &admin, f).await
    };
    assert!(matches!(delete(missing).await, Err(VideoError::NotFound)));
    let nothing = edit(admin, VideoChanges::default(), t0());
    let update = b.repo.update(missing, &admin, nothing).await;
    assert!(matches!(update, Err(VideoError::NotFound)));

    delete(video.id()).await.unwrap();
    let read = b.read.by_id(video.id()).await;
    assert!(matches!(read, Err(VideoError::NotFound)));
    let events = b.outbox.events_for(video.id()).await;
    assert_eq!(events, [VideoEvent::ADDED, VideoEvent::DELETED]);
}

/// The comparison and the order must agree on the id as well as the time, to
/// the last microsecond: otherwise rows are skipped or repeated at the seams.
async fn the_pages_follow_one_another_both_ways(b: Backend) {
    let at = t0();
    let mut expected = Vec::new();
    for n in 0..6 {
        let when = at + Duration::microseconds(n / 3);
        expected.push((when, added(&b, None, when).await.id()));
    }
    expected.sort_unstable();
    let mut expected: Vec<VideoId> = expected.into_iter().map(|(_, id)| id).collect();
    for sort in ["createdAt", "-createdAt"] {
        for limit in [1, 4, 50] {
            let walked = walk(&b, sort, limit, &expected).await;
            assert_eq!(walked, expected, "{sort} {limit}");
        }
        expected.reverse();
    }
}

/// Twenty concurrent edits of one video: if the lock were missing, some
/// would read the same old title and their changes would be lost.
async fn concurrent_edits_never_lose_an_update(b: Backend) {
    let id = added(&b, None, t0()).await.id();
    let start = Arc::new(tokio::sync::Barrier::new(20));
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..20 {
        let (repo, start) = (b.repo.clone(), start.clone());
        tasks.spawn(async move {
            let admin = person(Role::Admin);
            start.wait().await;
            let append: VideoUpdateFn<'_> = Box::new(move |video| {
                let title = format!("{}x", VideoView::from(&*video).title);
                let changes = VideoChanges {
                    title: Some(VideoTitle::new(&title).unwrap()),
                    ..Default::default()
                };
                Ok(video.edit(&admin, changes, t0()))
            });
            repo.update(id, &admin, append).await
        });
    }
    for result in tasks.join_all().await {
        result.unwrap();
    }
    let title = b.read.by_id(id).await.unwrap().title;
    assert_eq!(title, format!("Lavadero{}", "x".repeat(20)));
}

async fn a_refused_delete_keeps_the_video(b: Backend) {
    let video = added(&b, None, t0()).await;
    let admin = person(Role::Admin);
    let f = Box::new(|_: &Video| Err(VideoError::TitleRequired));
    let refused = b.repo.delete(video.id(), &admin, f).await;
    assert!(matches!(refused, Err(VideoError::TitleRequired)));
    let kept = b.read.by_id(video.id()).await.unwrap();
    assert_eq!(kept, VideoView::from(&video));
    let events = b.outbox.events_for(video.id()).await;
    assert_eq!(events, [VideoEvent::ADDED]);
}

/// A cursor is a place, not a row: deleting the last video of a page neither
/// skips nor repeats any of the ones still to come.
async fn a_cursor_outlives_the_deletion_of_its_video(b: Backend) {
    // Older than every other test's video, so an oldest-first list of the
    // shared database starts with these four.
    let at = t0() - Duration::days(365 * 30);
    let mut ids = Vec::new();
    for n in 0..4 {
        ids.push(added(&b, None, at + Duration::microseconds(n)).await.id());
    }
    let sort: Sort<CreationSort> = "createdAt".parse().unwrap();
    let request = SortedRequest::new(Some(2), sort, None).unwrap();
    let first = b.read.list(&request).await.unwrap();
    assert_eq!(first.items[1].id, ids[1]);
    let admin = person(Role::Admin);
    let gone = Box::new(move |video: &Video| Ok(video.delete(&admin)));
    b.repo.delete(ids[1], &admin, gone).await.unwrap();

    let request = SortedRequest::new(Some(2), sort, first.next).unwrap();
    let rest = b.read.list(&request).await.unwrap();
    let rest: Vec<VideoId> = rest.items.iter().map(|video| video.id).collect();
    assert_eq!(rest, [ids[2], ids[3]]);
}

/// Ten videos want the same code at once: one gets it.
async fn a_code_wanted_at_once_goes_to_one_video(b: Backend) {
    let code = new_code();
    let start = Arc::new(tokio::sync::Barrier::new(10));
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..10 {
        let id = added(&b, None, t0()).await.id();
        let (repo, start, code) = (b.repo.clone(), start.clone(), code.clone());
        tasks.spawn(async move {
            let admin = person(Role::Admin);
            start.wait().await;
            repo.update(id, &admin, edit(admin, code_change(code), t0()))
                .await
        });
    }
    let results = tasks.join_all().await;
    let refused = |r: &Result<_, _>| matches!(r, Err(VideoError::QrCodeTaken));
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(results.iter().filter(|r| refused(r)).count(), 9);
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
    every_field_is_read_as_it_was_added,
    an_id_and_a_code_are_used_once,
    an_update_saves_every_field_and_its_event,
    only_an_admin_changes_one_and_a_missing_one_is_not_found,
    the_pages_follow_one_another_both_ways,
    a_code_wanted_at_once_goes_to_one_video,
    concurrent_edits_never_lose_an_update,
    a_refused_delete_keeps_the_video,
    a_cursor_outlives_the_deletion_of_its_video,
);
