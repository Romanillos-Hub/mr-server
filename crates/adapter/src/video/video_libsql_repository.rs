//! libSQL repository and read model (Bunny Database, libsql-server). The SQL
//! and the stored shapes are SQLite's (same migrations); the client is the
//! `libsql` crate over HTTP. A write is one interactive transaction: it
//! starts with `BEGIN IMMEDIATE` (SQLite's `SELECT ... FOR UPDATE`), and the
//! outbox insert rides in it with the change, all or nothing.
use std::sync::Arc;

use async_trait::async_trait;
use libsql::{Connection, Transaction, TransactionBehavior, Value, params};
use serde::{Deserialize, Serialize};
use time::{
    OffsetDateTime, PrimitiveDateTime, format_description::BorrowedFormatItem,
    macros::format_description,
};
use tokio::sync::Notify;
use uuid::Uuid;

use app::{
    io::VideoView,
    query::{CreationSort, VideoReadModel},
};
use common::{
    messaging::to_envelopes,
    paginate::{Page, SortKey, SortedCursor, SortedRequest},
};
use domain::{
    Actor, WebAddress,
    link::{LinkContent, LinkDescription, LinkIcon, LinkKind, LinkName},
    must_be_admin,
    video::{
        Latitude, Longitude, Position, QrCode, Video, VideoContent, VideoDeleteFn,
        VideoDescription, VideoError, VideoEvent, VideoId, VideoLinks, VideoRepository, VideoTitle,
        VideoUpdateFn,
    },
};

pub struct VideoLibsqlRepository {
    db: Arc<libsql::Database>,
    /// Pinged after each commit so the outbox dispatcher runs immediately
    /// instead of waiting for its next poll.
    outbox_wake: Arc<Notify>,
}

/// Fixed width (always six fraction digits, always `Z`), so text order is
/// time order.
const TIMESTAMP: &[BorrowedFormatItem<'static>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6]Z");

fn to_text(t: OffsetDateTime) -> Result<String, VideoError> {
    t.to_offset(time::UtcOffset::UTC)
        .format(TIMESTAMP)
        .map_err(VideoError::infra)
}

fn blob(id: Uuid) -> Vec<u8> {
    id.as_bytes().to_vec()
}

/// Typed reads of one row, by column position.
struct Columns(libsql::Row);

impl Columns {
    fn uuid(&self, column: i32) -> Result<Uuid, VideoError> {
        let bytes: Vec<u8> = self.0.get(column).map_err(VideoError::infra)?;
        Uuid::from_slice(&bytes).map_err(VideoError::infra)
    }
    fn text(&self, column: i32) -> Result<String, VideoError> {
        self.0.get(column).map_err(VideoError::infra)
    }
    fn optional_text(&self, column: i32) -> Result<Option<String>, VideoError> {
        self.0.get(column).map_err(VideoError::infra)
    }
    fn degrees(&self, column: i32) -> Result<f64, VideoError> {
        self.0.get(column).map_err(VideoError::infra)
    }
    fn time(&self, column: i32) -> Result<OffsetDateTime, VideoError> {
        Ok(PrimitiveDateTime::parse(&self.text(column)?, TIMESTAMP)
            .map_err(VideoError::infra)?
            .assume_utc())
    }
}

async fn fetch_all(
    conn: &Connection,
    sql: &str,
    params: impl libsql::params::IntoParams,
) -> Result<Vec<Columns>, VideoError> {
    let mut rows = conn.query(sql, params).await.map_err(VideoError::infra)?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().await.map_err(VideoError::infra)? {
        out.push(Columns(row));
    }
    Ok(out)
}

async fn fetch_one(
    conn: &Connection,
    sql: &str,
    params: impl libsql::params::IntoParams,
) -> Result<Option<Columns>, VideoError> {
    Ok(fetch_all(conn, sql, params).await?.into_iter().next())
}

/// What the list is ordered by: the same value as in the column.
fn position(_: CreationSort, video: &VideoView) -> (SortKey, Uuid) {
    (SortKey::Time(video.created_at), video.id.as_uuid())
}

/// One page of `select`, of the rows for which every condition of `wanted`
/// holds (SQL with a `?` for each of `values`, in order).
async fn fetch_page(
    conn: &Connection,
    select: &str,
    mut wanted: Vec<&'static str>,
    mut values: Vec<Value>,
    page: &SortedRequest<CreationSort>,
) -> Result<Vec<Columns>, VideoError> {
    let (after, direction) = if page.sort().descending {
        ("(created_at, id) < (?, ?)", "DESC")
    } else {
        ("(created_at, id) > (?, ?)", "ASC")
    };
    if let Some(cursor) = page.after() {
        let SortKey::Time(at) = &cursor.key else {
            return Err(VideoError::infra("a list by date with a text cursor"));
        };
        wanted.push(after);
        values.push(to_text(*at)?.into());
        values.push(blob(cursor.id).into());
    }
    values.push(page.fetch().into());
    let filter = if wanted.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", wanted.join(" AND "))
    };
    let sql = format!("{select} {filter} ORDER BY created_at {direction}, id {direction} LIMIT ?");
    fetch_all(conn, &sql, values).await
}

impl VideoLibsqlRepository {
    pub fn new(db: Arc<libsql::Database>, outbox_wake: Arc<Notify>) -> Self {
        Self { db, outbox_wake }
    }

    fn conn(&self) -> Result<Connection, VideoError> {
        self.db.connect().map_err(VideoError::infra)
    }

    async fn begin(&self) -> Result<Transaction, VideoError> {
        self.conn()?
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await
            .map_err(VideoError::infra)
    }

    /// Commit on `Ok`, roll back on `Err`. Explicit, because dropping a
    /// remote transaction only rolls back on a best-effort background task.
    async fn finish<T>(
        &self,
        tx: Transaction,
        result: Result<T, VideoError>,
    ) -> Result<T, VideoError> {
        match result {
            Ok(done) => {
                tx.commit().await.map_err(VideoError::infra)?;
                self.outbox_wake.notify_waiters();
                Ok(done)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }

    async fn append_outbox(tx: &Transaction, events: &[VideoEvent]) -> Result<(), VideoError> {
        for e in to_envelopes(events) {
            tx.execute(
                "INSERT INTO outbox (id, name, payload, correlation_id, traceparent)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    blob(e.id),
                    e.name,
                    e.payload.to_string(),
                    e.correlation_id,
                    e.traceparent
                ],
            )
            .await
            .map_err(VideoError::infra)?;
        }
        Ok(())
    }

    /// `BEGIN IMMEDIATE` already holds the lock.
    async fn load(conn: &Connection, id: VideoId) -> Result<Video, VideoError> {
        fetch_one(
            conn,
            &format!("{SELECT} WHERE id = ?1"),
            [blob(id.as_uuid())],
        )
        .await?
        .ok_or(VideoError::NotFound)
        .and_then(|row| to_video(&row))
    }

    async fn insert(
        tx: &Transaction,
        video: &Video,
        events: &[VideoEvent],
    ) -> Result<(), VideoError> {
        let content = video.content();
        tx.execute(
            "INSERT INTO videos (id, title, description, image_url, video_url, latitude,
                 longitude, download_url, post_url, qr_code, video_links, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                blob(video.id().as_uuid()),
                content.title.as_str(),
                content.description.as_str(),
                content.image_url.as_str(),
                content.video_url.as_str(),
                content.position.latitude.degrees(),
                content.position.longitude.degrees(),
                content.download_url.as_str(),
                content.post_url.as_str(),
                content.qr_code.as_ref().map(QrCode::as_str),
                links_to_json(&content.links)?,
                to_text(video.created_at())?,
                to_text(video.updated_at())?
            ],
        )
        .await
        .map_err(refused)?;
        Self::append_outbox(tx, events).await
    }

    async fn change(
        tx: &Transaction,
        id: VideoId,
        f: VideoUpdateFn<'_>,
    ) -> Result<Video, VideoError> {
        let mut video = Self::load(tx, id).await?;
        let events = f(&mut video)?;
        let content = video.content();
        tx.execute(
            "UPDATE videos SET title = ?1, description = ?2, image_url = ?3, video_url = ?4,
                 latitude = ?5, longitude = ?6, download_url = ?7, post_url = ?8, qr_code = ?9,
                 video_links = ?10, updated_at = ?11
             WHERE id = ?12",
            params![
                content.title.as_str(),
                content.description.as_str(),
                content.image_url.as_str(),
                content.video_url.as_str(),
                content.position.latitude.degrees(),
                content.position.longitude.degrees(),
                content.download_url.as_str(),
                content.post_url.as_str(),
                content.qr_code.as_ref().map(QrCode::as_str),
                links_to_json(&content.links)?,
                to_text(video.updated_at())?,
                blob(id.as_uuid())
            ],
        )
        .await
        .map_err(refused)?;
        Self::append_outbox(tx, &events).await?;
        Ok(video)
    }

    async fn remove(tx: &Transaction, id: VideoId, f: VideoDeleteFn<'_>) -> Result<(), VideoError> {
        let events = f(&Self::load(tx, id).await?)?;
        // Said here too, and not left to `ON DELETE CASCADE`: SQLite ignores
        // it on a connection that has not turned foreign keys on.
        for sql in [
            "DELETE FROM comments WHERE video_id = ?1",
            "DELETE FROM videos WHERE id = ?1",
        ] {
            tx.execute(sql, [blob(id.as_uuid())])
                .await
                .map_err(VideoError::infra)?;
        }
        Self::append_outbox(tx, &events).await
    }
}

/// Which of the two unique columns refused a write. Hrana reports SQLite's
/// message; there is no typed code.
fn refused(e: libsql::Error) -> VideoError {
    let message = e.to_string();
    if !message.contains("UNIQUE constraint failed") {
        VideoError::infra(e)
    } else if message.contains("videos.qr_code") {
        VideoError::QrCodeTaken
    } else {
        VideoError::AlreadyExists
    }
}

const SELECT: &str = "SELECT id, title, description, image_url, video_url, latitude, longitude,
            download_url, post_url, qr_code, video_links, created_at, updated_at
     FROM videos";

/// One element of the `video_links` column.
#[derive(Serialize, Deserialize)]
struct StoredLink {
    kind: String,
    name: String,
    icon: String,
    href: String,
    description: Option<String>,
}

fn links_to_json(links: &VideoLinks) -> Result<String, VideoError> {
    let stored: Vec<_> = links
        .iter()
        .map(|link| StoredLink {
            kind: link.kind.as_str().to_owned(),
            name: link.name.as_str().to_owned(),
            icon: link.icon.as_str().to_owned(),
            href: link.href.as_str().to_owned(),
            description: link.description.as_ref().map(|d| d.as_str().to_owned()),
        })
        .collect();
    serde_json::to_string(&stored).map_err(VideoError::infra)
}

fn links_from_json(json: &str) -> Result<VideoLinks, VideoError> {
    let stored: Vec<StoredLink> = serde_json::from_str(json).map_err(VideoError::infra)?;
    let links = stored.iter().map(|link| {
        Ok(LinkContent {
            kind: LinkKind::new(&link.kind).map_err(VideoError::infra)?,
            name: LinkName::new(&link.name).map_err(VideoError::infra)?,
            icon: LinkIcon::new(&link.icon).map_err(VideoError::infra)?,
            href: WebAddress::new(&link.href).map_err(VideoError::infra)?,
            description: LinkDescription::optional(link.description.as_deref().unwrap_or(""))
                .map_err(VideoError::infra)?,
        })
    });
    VideoLinks::new(links.collect::<Result<_, VideoError>>()?).map_err(VideoError::infra)
}

/// From the columns of `SELECT`.
fn to_video(row: &Columns) -> Result<Video, VideoError> {
    let address = |column| WebAddress::new(&row.text(column)?).map_err(VideoError::infra);
    let content = VideoContent {
        title: VideoTitle::new(&row.text(1)?).map_err(VideoError::infra)?,
        description: VideoDescription::new(&row.text(2)?).map_err(VideoError::infra)?,
        image_url: address(3)?,
        video_url: address(4)?,
        position: Position {
            latitude: Latitude::new(row.degrees(5)?).map_err(VideoError::infra)?,
            longitude: Longitude::new(row.degrees(6)?).map_err(VideoError::infra)?,
        },
        download_url: address(7)?,
        post_url: address(8)?,
        qr_code: row
            .optional_text(9)?
            .map(|code| QrCode::new(&code))
            .transpose()
            .map_err(VideoError::infra)?,
        links: links_from_json(&row.text(10)?)?,
    };
    Ok(Video::rehydrate(
        VideoId::from_uuid(row.uuid(0)?),
        content,
        row.time(11)?,
        row.time(12)?,
    ))
}

fn view(row: &Columns) -> Result<VideoView, VideoError> {
    to_video(row).map(|video| VideoView::from(&video))
}

#[async_trait]
impl VideoRepository for VideoLibsqlRepository {
    async fn add(&self, video: &Video, events: &[VideoEvent]) -> Result<(), VideoError> {
        let tx = self.begin().await?;
        let result = Self::insert(&tx, video, events).await;
        self.finish(tx, result).await
    }

    async fn update(
        &self,
        id: VideoId,
        actor: &Actor,
        f: VideoUpdateFn<'_>,
    ) -> Result<Video, VideoError> {
        must_be_admin(actor)?;
        let tx = self.begin().await?;
        let result = Self::change(&tx, id, f).await;
        self.finish(tx, result).await
    }

    async fn delete(
        &self,
        id: VideoId,
        actor: &Actor,
        f: VideoDeleteFn<'_>,
    ) -> Result<(), VideoError> {
        must_be_admin(actor)?;
        let tx = self.begin().await?;
        let result = Self::remove(&tx, id, f).await;
        self.finish(tx, result).await
    }
}

#[async_trait]
impl VideoReadModel for VideoLibsqlRepository {
    async fn list(
        &self,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<VideoView, SortedCursor>, VideoError> {
        let rows = fetch_page(&self.conn()?, SELECT, vec![], vec![], page).await?;
        let videos = rows.iter().map(view).collect::<Result<_, _>>()?;
        Ok(page.page(videos, position))
    }

    async fn by_id(&self, id: VideoId) -> Result<VideoView, VideoError> {
        let video = Self::load(&self.conn()?, id).await?;
        Ok(VideoView::from(&video))
    }

    async fn by_qr_code(&self, code: &QrCode) -> Result<Option<VideoView>, VideoError> {
        fetch_one(
            &self.conn()?,
            &format!("{SELECT} WHERE qr_code = ?1"),
            [code.as_str()],
        )
        .await?
        .map(|row| view(&row))
        .transpose()
    }

    async fn by_ids(&self, ids: &[VideoId]) -> Result<Vec<VideoView>, VideoError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let places = vec!["?"; ids.len()].join(", ");
        let ids: Vec<Value> = ids.iter().map(|id| blob(id.as_uuid()).into()).collect();
        let sql = format!("{SELECT} WHERE id IN ({places})");
        let rows = fetch_all(&self.conn()?, &sql, ids).await?;
        rows.iter().map(view).collect()
    }
}
