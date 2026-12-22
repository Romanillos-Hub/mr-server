//! The world of the video, link, comment, JSON:API and permanent address tests: the
//! real routers where the server puts them, people with and without an
//! account, the in-memory adapters and a controllable clock.
use std::sync::{
    Arc,
    atomic::{AtomicI64, Ordering},
};
use std::time::Duration;

use adapter::{
    activity::ActivityMemoryRepository, comment::CommentMemoryRepository,
    file::FileMemoryRepository, identity::IdentityMemoryStore, link::LinkMemoryRepository,
    note::NoteMemoryRepository, organization::OrganizationMemoryRepository,
    password_hasher_argon2::PasswordHasherArgon2, random_bytes_os::RandomBytesOs,
    storage::StorageMemory, token_signer_ed25519::TokenSignerEd25519, video::VideoMemoryRepository,
};
use app::{
    Application, Clock, IdentityOutputs, Outputs,
    command::{CreateUser, PasswordGrant},
    token_issuer::TokenConfig,
};
use axum::{
    Router,
    body::Body,
    http::{self, HeaderMap, Method, Request, header},
    response::Response,
};
use common::{
    auth::JwtAuthenticator,
    file::{DEFAULT_MAX_UPLOAD_BYTES, LinkSigner},
    jsonapi::MEDIA_TYPE,
    messaging::Envelope,
    rate_limit::RateLimit,
};
use domain::{
    UserId,
    comment::CommentId,
    identity::{Email, Locale, PlainPassword, RoleName},
    link::LinkId,
    video::VideoId,
};
use http_body_util::BodyExt;
use port::http::{file::FileHttpConfig, permanent_address, router};
use serde_json::{Value, json};
use time::OffsetDateTime;
use tower::ServiceExt;

const ISSUER: &str = "http://mr-server.test";
const AUDIENCE: &str = "mr-server";
const PASSWORD: &str = "correct horse battery staple";
/// Where the caller connects from: what the limit of comments counts by.
const CLIENT_IP: &str = "x-real-ip";

struct TestClock(AtomicI64);

impl Clock for TestClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(self.0.load(Ordering::SeqCst)).unwrap()
    }
}

/// The `Authorization` header of someone signed in.
pub struct Person(String);

/// Someone without an account, or without having signed in.
pub const ANYONE: Option<&Person> = None;

/// Status, slug and where it points.
pub type Refusal = (u16, &'static str, &'static str);

pub struct Answer {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Value,
}

impl Answer {
    /// Status, slug and where it points: a refusal, whole.
    pub fn refusal(&self) -> (u16, &str, &str) {
        let error = &self.body["errors"][0];
        let source = &error["source"];
        let at = source["pointer"].as_str().or(source["parameter"].as_str());
        let code = error["code"].as_str().unwrap_or("no error");
        (self.status, code, at.unwrap_or(""))
    }

    pub fn ok(self) -> Value {
        assert!((200..300).contains(&self.status), "{}", self.body);
        self.body
    }

    /// Where a redirect leads.
    pub fn leads_to(&self) -> (u16, &str) {
        let location = self.headers.get(header::LOCATION);
        let location = location.map_or("nowhere", |v| v.to_str().unwrap());
        (self.status, location)
    }
}

pub struct Village {
    router: Router,
    application: Arc<Application>,
    clock: Arc<TestClock>,
    videos: Arc<VideoMemoryRepository>,
    pub admin: Person,
    /// Signed in, without the admin role.
    pub member: Person,
    _dir: tempfile::TempDir,
}

impl Village {
    pub async fn new() -> Self {
        Self::with_limit(0, Duration::from_secs(1)).await
    }

    /// From one address, `burst` comments at once, then one every `refill`;
    /// a `burst` of 0 is no limit.
    pub async fn with_limit(burst: i64, refill: Duration) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let signer =
            TokenSignerEd25519::load_or_generate(&dir.path().join("auth.key"), ISSUER, AUDIENCE)
                .unwrap();
        let auth =
            JwtAuthenticator::new(signer.public_key_pem().as_bytes(), ISSUER, AUDIENCE).unwrap();
        let store = Arc::new(IdentityMemoryStore::default());
        let videos = Arc::new(VideoMemoryRepository::default());
        let outbox = videos.clone();
        let links = Arc::new(LinkMemoryRepository::default());
        let comments = Arc::new(CommentMemoryRepository::new(videos.clone()));
        let clock = Arc::new(TestClock(AtomicI64::new(1_800_000_000)));
        let application = Arc::new(Application::new(Outputs {
            videos: videos.clone(),
            videos_read: videos,
            links: links.clone(),
            links_read: links,
            comments: comments.clone(),
            comments_read: comments,
            notes: Arc::<NoteMemoryRepository>::default(),
            note_read: Arc::<NoteMemoryRepository>::default(),
            files: Arc::<FileMemoryRepository>::default(),
            file_read: Arc::<FileMemoryRepository>::default(),
            organizations: Arc::<OrganizationMemoryRepository>::default(),
            organizations_read: Arc::<OrganizationMemoryRepository>::default(),
            activities: Arc::new(ActivityMemoryRepository::new(Arc::default())),
            activities_read: Arc::new(ActivityMemoryRepository::new(Arc::default())),
            storage: Arc::new(StorageMemory::new()),
            clock: clock.clone(),
            identity: IdentityOutputs {
                users: store.clone(),
                refresh: store,
                hasher: Arc::new(PasswordHasherArgon2),
                signer: Arc::new(signer),
                random: Arc::new(RandomBytesOs),
                tokens: TokenConfig::default(),
            },
        }));
        let files = FileHttpConfig::new(
            LinkSigner::derive(b"test signing key", "files"),
            DEFAULT_MAX_UPLOAD_BYTES,
        );
        let limit = RateLimit::bucket(burst, refill, Some(CLIENT_IP)).unwrap();
        let api = router(application.clone(), Arc::new(auth), files, &limit);
        let admin = person(&application, "admin").await;
        let member = person(&application, "member").await;
        Self {
            router: Router::new()
                .nest("/api", api)
                .merge(permanent_address::router(application.clone())),
            application,
            clock,
            videos: outbox,
            admin,
            member,
            _dir: dir,
        }
    }

    /// A second later: what is made next is newer.
    pub fn tick(&self) {
        self.clock.0.fetch_add(1, Ordering::SeqCst);
    }

    pub fn application(&self) -> &Application {
        &self.application
    }

    /// The events of videos and comments, oldest first.
    pub fn outbox(&self) -> Vec<Envelope> {
        self.videos.outbox()
    }

    /// Someone signed in with `role`.
    pub async fn person(&self, role: &str) -> Person {
        person(&self.application, role).await
    }

    pub async fn send(&self, request: Request<Body>) -> Response {
        self.router.clone().oneshot(request).await.unwrap()
    }

    /// `path` is whole: `/api/videos`, `/video`.
    pub async fn call(
        &self,
        by: Option<&Person>,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Answer {
        self.call_from("203.0.113.1", by, method, path, body).await
    }

    pub async fn call_from(
        &self,
        address: &str,
        by: Option<&Person>,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Answer {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(CLIENT_IP, address);
        if let Some(Person(bearer)) = by {
            request = request.header(header::AUTHORIZATION, bearer);
        }
        let request = match body {
            Some(json) => request
                .header(header::CONTENT_TYPE, MEDIA_TYPE)
                .body(Body::from(json.to_string())),
            None => request.body(Body::empty()),
        };
        let response = self.router.clone().oneshot(request.unwrap()).await.unwrap();
        let (status, headers) = (response.status().as_u16(), response.headers().clone());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Answer {
            status,
            headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }

    pub async fn get(&self, by: Option<&Person>, path: &str) -> Answer {
        self.call(by, Method::GET, path, None).await
    }

    pub async fn post(&self, by: Option<&Person>, path: &str, body: Value) -> Answer {
        self.call(by, Method::POST, path, Some(body)).await
    }

    /// An action: no body at all.
    pub async fn act(&self, by: Option<&Person>, path: &str) -> Answer {
        self.call(by, Method::POST, path, None).await
    }

    pub async fn delete(&self, by: Option<&Person>, path: &str) -> Answer {
        self.call(by, Method::DELETE, path, None).await
    }

    /// Change `attributes` of the resource `/api/<kind>/<id>`.
    pub async fn patch(
        &self,
        by: Option<&Person>,
        kind: &str,
        id: &str,
        attributes: Value,
    ) -> Answer {
        let body = json!({ "data": { "type": kind, "id": id, "attributes": attributes } });
        let path = format!("/api/{kind}/{id}");
        self.call(by, Method::PATCH, &path, Some(body)).await
    }

    /// A video with `title`, and with `attributes` over the usual ones.
    pub async fn video(&self, title: &str, attributes: Value) -> String {
        let body = video(title, attributes);
        self.tick();
        let made = self.post(Some(&self.admin), "/api/videos", body).await;
        made.ok()["data"]["id"].as_str().unwrap().to_owned()
    }

    pub async fn link(&self, name: &str) -> String {
        self.tick();
        let made = self.post(Some(&self.admin), "/api/links", link(name)).await;
        made.ok()["data"]["id"].as_str().unwrap().to_owned()
    }

    /// Sent by someone without an account, so pending.
    pub async fn comment(&self, video: &str, name: &str) -> String {
        self.tick();
        let body = comment(video, name, "Aquí lavaba mi abuela");
        let made = self.post(ANYONE, "/api/comments", body).await;
        made.ok()["data"]["id"].as_str().unwrap().to_owned()
    }

    pub async fn approved_comment(&self, video: &str, name: &str) -> String {
        let id = self.comment(video, name).await;
        let approve = format!("/api/comments/{id}/approve");
        self.act(Some(&self.admin), &approve).await.ok();
        id
    }

    /// One attribute of everything in a list, in order.
    pub async fn each(&self, by: Option<&Person>, list: &str, attribute: &str) -> Vec<String> {
        let body = self.get(by, list).await.ok();
        let resources = body["data"].as_array().unwrap().iter();
        resources
            .map(|r| r["attributes"][attribute].as_str().unwrap().to_owned())
            .collect()
    }

    /// Whoever may not write, and what they are told.
    pub fn not_admins(&self) -> [(Option<&Person>, Refusal); 2] {
        [
            (ANYONE, (401, "unauthenticated", "")),
            (Some(&self.member), (403, "admins-only", "")),
        ]
    }
}

async fn person(application: &Application, role: &str) -> Person {
    let email = format!("{role}@mr-server.test");
    let account = CreateUser {
        id: UserId::generate(),
        email: Email::parse(&email).unwrap(),
        locale: Locale::parse("es").unwrap(),
        password: PlainPassword::parse(PASSWORD.into()).unwrap(),
        roles: vec![RoleName::parse(role).unwrap()],
    };
    let command = &application.command;
    command.create_user.handle(account).await.unwrap();
    let grant = PasswordGrant {
        username: email,
        password: PASSWORD.into(),
    };
    let pair = command.password_grant.handle(grant).await.unwrap();
    Person(format!("Bearer {}", pair.access_token))
}

/// For a request the methods of `Village` cannot make.
pub fn request(by: Option<&Person>, path: &str) -> http::request::Builder {
    let request = Request::builder().uri(path);
    match by {
        Some(Person(bearer)) => request.header(header::AUTHORIZATION, bearer),
        None => request,
    }
}

/// A whole video to add; `attributes` go over the usual ones.
pub fn video(title: &str, attributes: Value) -> Value {
    let mut body = json!({ "data": {
        "type": "videos",
        "id": VideoId::generate(),
        "attributes": {
            "title": title,
            "description": "Aquí se lavaba la ropa.\nHasta 1970.",
            "imageUrl": "https://ejemplo.org/imagen.jpg",
            "videoUrl": "https://ejemplo.org/video",
            "position": { "latitude": 41.259_072_1, "longitude": -2.596_778_6 },
            "downloadUrl": "https://ejemplo.org/descarga",
            "postUrl": "https://blog.romanillos.net/lavadero/",
        },
    } });
    let Value::Object(attributes) = attributes else {
        panic!("attributes are an object");
    };
    for (name, value) in attributes {
        body["data"]["attributes"][name] = value;
    }
    body
}

/// One of a video's links.
pub fn video_link(name: &str, href: &str) -> Value {
    json!({
        "kind": "video", "name": name, "icon": "video", "href": href,
        "description": format!("{name}, entero"),
    })
}

/// A whole general link to add.
pub fn link(name: &str) -> Value {
    json!({ "data": {
        "type": "links",
        "id": LinkId::generate(),
        "attributes": {
            "kind": "document",
            "name": name,
            "icon": "https://ejemplo.org/icono.webp",
            "href": "https://ejemplo.org/enlace",
            "description": format!("{name}, entero"),
        },
    } })
}

pub fn comment(video: &str, name: &str, text: &str) -> Value {
    json!({ "data": {
        "type": "comments",
        "id": CommentId::generate(),
        "attributes": { "name": name, "text": text },
        "relationships": { "video": { "data": { "type": "videos", "id": video } } },
    } })
}
