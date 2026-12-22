//! `Application` built over the memory adapters, with a clock that only
//! moves when a test says so, and the shortcuts the tests share.
use std::sync::{
    Arc,
    atomic::{AtomicI64, Ordering},
};

use adapter::{
    activity::ActivityMemoryRepository, comment::CommentMemoryRepository,
    file::FileMemoryRepository, identity::IdentityMemoryStore, link::LinkMemoryRepository,
    note::NoteMemoryRepository, organization::OrganizationMemoryRepository,
    password_hasher_argon2::PasswordHasherArgon2, random_bytes_os::RandomBytesOs,
    storage::StorageMemory, token_signer_ed25519::TokenSignerEd25519, video::VideoMemoryRepository,
};
use app::{
    Application, Clock, IdentityOutputs, Outputs,
    command::{AddVideo, CreateUser, UploadFile, WriteNote},
    token_issuer::TokenConfig,
};
use bytes::Bytes;
use domain::{
    Actor, Role, UserId, WebAddress,
    file::{FileId, FileName},
    identity::{Email, Locale, PlainPassword, RoleName},
    note::{Body, NoteId, Title},
    video::{
        Latitude, Longitude, Position, QrCode, VideoContent, VideoDescription, VideoId, VideoLinks,
        VideoTitle,
    },
};
use time::OffsetDateTime;
use uuid::Uuid;

/// The blog post of every video `add_video` adds.
pub const POST: &str = "https://blog.romanillos.net/lavadero/";

pub const PASSWORD: &str = "correct horse battery staple";

/// Moves only when a test says so, one second at a time.
pub struct TestClock(AtomicI64);

impl Clock for TestClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(self.0.load(Ordering::SeqCst)).unwrap()
    }
}

pub struct MemoryApplication {
    pub app: Application,
    pub notes: Arc<NoteMemoryRepository>,
    pub files: Arc<FileMemoryRepository>,
    pub videos: Arc<VideoMemoryRepository>,
    pub storage: Arc<StorageMemory>,
    pub clock: Arc<TestClock>,
    _dir: tempfile::TempDir,
}

impl MemoryApplication {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let signer =
            TokenSignerEd25519::load_or_generate(&dir.path().join("auth.key"), "iss", "aud")
                .unwrap();
        let notes = Arc::new(NoteMemoryRepository::default());
        let files = Arc::new(FileMemoryRepository::default());
        let organizations = Arc::new(OrganizationMemoryRepository::default());
        let activities = Arc::new(ActivityMemoryRepository::new(organizations.clone()));
        let storage = Arc::new(StorageMemory::new());
        let identity = Arc::new(IdentityMemoryStore::default());
        let clock = Arc::new(TestClock(AtomicI64::new(1_700_000_000)));
        let videos = Arc::new(VideoMemoryRepository::default());
        let links = Arc::new(LinkMemoryRepository::default());
        let comments = Arc::new(CommentMemoryRepository::new(videos.clone()));
        let app = Application::new(Outputs {
            videos: videos.clone(),
            videos_read: videos.clone(),
            links: links.clone(),
            links_read: links,
            comments: comments.clone(),
            comments_read: comments,
            notes: notes.clone(),
            note_read: notes.clone(),
            files: files.clone(),
            file_read: files.clone(),
            organizations: organizations.clone(),
            organizations_read: organizations.clone(),
            activities: activities.clone(),
            activities_read: activities.clone(),
            storage: storage.clone(),
            clock: clock.clone(),
            identity: IdentityOutputs {
                users: identity.clone(),
                refresh: identity,
                hasher: Arc::new(PasswordHasherArgon2),
                signer: Arc::new(signer),
                random: Arc::new(RandomBytesOs),
                tokens: TokenConfig::default(),
            },
        });
        Self {
            app,
            notes,
            files,
            videos,
            storage,
            clock,
            _dir: dir,
        }
    }

    pub fn tick(&self) {
        self.clock.0.fetch_add(1, Ordering::SeqCst);
    }

    /// A user with `roles` and `PASSWORD`; returns their id and email.
    pub async fn create_user(&self, roles: &[&str]) -> (UserId, String) {
        let id = UserId::generate();
        let email = format!("{}@mr-server.test", Uuid::now_v7().simple());
        self.app
            .command
            .create_user
            .handle(CreateUser {
                id,
                email: Email::parse(&email).unwrap(),
                locale: Locale::parse("es").unwrap(),
                password: PlainPassword::parse(PASSWORD.into()).unwrap(),
                roles: roles.iter().map(|r| RoleName::parse(r).unwrap()).collect(),
            })
            .await
            .unwrap();
        (id, email)
    }

    pub async fn add_video(&self, code: &str) -> VideoId {
        let address = || WebAddress::new(POST).unwrap();
        let video_id = VideoId::generate();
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
            qr_code: Some(QrCode::new(code).unwrap()),
            links: VideoLinks::default(),
        };
        let cmd = AddVideo {
            video_id,
            actor: admin(),
            content,
        };
        self.app.command.add_video.handle(cmd).await.unwrap();
        video_id
    }

    pub async fn write_note(&self, by: &Actor, title: &str) -> NoteId {
        let note_id = NoteId::generate();
        self.app
            .command
            .write_note
            .handle(WriteNote {
                note_id,
                actor: *by,
                title: Title::new(title).unwrap(),
                body: Body::new("").unwrap(),
            })
            .await
            .unwrap();
        note_id
    }

    pub async fn upload_file(&self, by: &Actor, name: &str, bytes: &'static [u8]) -> FileId {
        let file_id = FileId::generate();
        self.app
            .command
            .upload_file
            .handle(UploadFile {
                file_id,
                actor: *by,
                name: FileName::new(name).unwrap(),
                bytes: Bytes::from_static(bytes),
            })
            .await
            .unwrap();
        file_id
    }
}

pub fn member() -> Actor {
    Actor {
        id: UserId::generate(),
        role: Role::Member,
    }
}

pub fn admin() -> Actor {
    Actor {
        id: UserId::generate(),
        role: Role::Admin,
    }
}
