//! Which adapter implements each port, chosen from the configuration: the
//! repositories for the backend `DATABASE_URL` chose (one match, one arm
//! per backend, each between `db:<backend>` markers, `script/prune.sh`).
use std::sync::Arc;

use app::query::{CommentReadModel, LinkReadModel, VideoReadModel};
use common::outbox::{self, OutboxStore};

use crate::db::Db;
use domain::{
    comment::CommentRepository,
    identity::{RefreshStore, UserStore},
    link::LinkRepository,
    video::VideoRepository,
};
use tokio::sync::Notify;

/// Every adapter, for the backend `DATABASE_URL` chose. One arm per backend,
/// each between `db:<backend>` markers (`script/prune.sh`).
pub struct Adapters {
    pub users: Arc<dyn UserStore>,
    pub refresh: Arc<dyn RefreshStore>,
    pub videos: Arc<dyn VideoRepository>,
    pub videos_read: Arc<dyn VideoReadModel>,
    pub links: Arc<dyn LinkRepository>,
    pub links_read: Arc<dyn LinkReadModel>,
    pub comments: Arc<dyn CommentRepository>,
    pub comments_read: Arc<dyn CommentReadModel>,
    pub outbox: Arc<dyn OutboxStore>,
}

impl Adapters {
    pub fn new(db: &Db, wake: &Arc<Notify>) -> Self {
        match db {
            Db::Libsql(database) => {
                use adapter::comment::CommentLibsqlRepository;
                use adapter::identity::IdentityLibsqlStore;
                use adapter::link::LinkLibsqlRepository;
                use adapter::video::VideoLibsqlRepository;
                // One Database (one HTTP client) for the whole app.
                let identity = Arc::new(IdentityLibsqlStore::new(database.clone()));
                let videos = Arc::new(VideoLibsqlRepository::new(database.clone(), wake.clone()));
                let links = Arc::new(LinkLibsqlRepository::new(database.clone()));
                let comments =
                    Arc::new(CommentLibsqlRepository::new(database.clone(), wake.clone()));
                Self {
                    users: identity.clone(),
                    refresh: identity,
                    videos: videos.clone(),
                    videos_read: videos,
                    links: links.clone(),
                    links_read: links,
                    comments: comments.clone(),
                    comments_read: comments,
                    outbox: Arc::new(outbox::OutboxLibsqlStore(database.clone())),
                }
            }
        }
    }
}
