//! Which adapter implements each port, chosen from the configuration: the
//! repositories for the backend `DATABASE_URL` chose (one match, one arm
//! per backend, each between `db:<backend>` markers, `script/prune.sh`)
//! and the mailer for `SMTP_URL`.
use std::sync::Arc;

use adapter::mailer::{MailerLog, MailerSmtp};
use app::{
    mailer::Mailer,
    query::{CommentReadModel, LinkReadModel, VideoReadModel},
};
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

/// The hub rule for email, mirroring `DATABASE_URL`: SMTP when `SMTP_URL` is set
/// (`MAIL_FROM` is then required), otherwise emails are logged instead of
/// sent, and startup says so.
///
/// Call it from inside the tokio runtime (the SMTP connection pool starts a
/// background task).
pub fn mailer(smtp_url: Option<&str>, mail_from: Option<&str>) -> Result<Arc<dyn Mailer>, String> {
    if let Some(url) = smtp_url.map(str::trim).filter(|u| !u.is_empty()) {
        let from = mail_from.ok_or("SMTP_URL is set, so MAIL_FROM is required")?;
        let mailer = MailerSmtp::new(url, from)?;
        // Never log the URL: it contains the password.
        tracing::info!(transport = "smtp", "outbound email ready");
        Ok(Arc::new(mailer))
    } else {
        tracing::warn!("SMTP_URL is not set; emails will be logged, not sent");
        Ok(Arc::new(MailerLog))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Building the SMTP connection pool needs a tokio runtime, as in `main`.
    #[tokio::test]
    async fn the_mailer_follows_smtp_url() {
        assert!(mailer(None, None).is_ok(), "no SMTP_URL: log-only mailer");
        assert!(mailer(Some(""), None).is_ok());
        let err = mailer(Some("smtp://u:p@localhost:1025"), None)
            .err()
            .unwrap();
        assert!(err.contains("MAIL_FROM"));
        let err = mailer(Some("http://u:secret@host"), Some("Hub <hub@example.es>"))
            .err()
            .unwrap();
        assert!(
            !err.contains("secret"),
            "config errors must not echo credentials"
        );
        assert!(mailer(Some("smtp://localhost:1025"), Some("Hub <hub@example.es>")).is_ok());
    }
}
