//! libSQL repository and read model (Bunny Database, libsql-server): see
//! `video_libsql_repository.rs`.
use std::sync::Arc;

use async_trait::async_trait;
use libsql::{Connection, Transaction, TransactionBehavior, Value, params};

use time::{
    OffsetDateTime, PrimitiveDateTime, format_description::BorrowedFormatItem,
    macros::format_description,
};
use tokio::sync::Notify;
use uuid::Uuid;

use app::{
    io::CommentView,
    query::{CommentReadModel, CreationSort},
};
use common::{
    messaging::to_envelopes,
    paginate::{Page, SortKey, SortedCursor, SortedRequest},
};
use domain::{
    Actor, Viewer,
    comment::{
        Comment, CommentDeleteFn, CommentError, CommentEvent, CommentId, CommentName,
        CommentRecord, CommentRepository, CommentState, CommentText, CommentUpdateFn, can_view,
    },
    must_be_admin,
    video::VideoId,
};

pub struct CommentLibsqlRepository {
    db: Arc<libsql::Database>,
    /// Pinged after each commit so the outbox dispatcher runs immediately
    /// instead of waiting for its next poll.
    outbox_wake: Arc<Notify>,
}

/// Fixed width (always six fraction digits, always `Z`), so text order is
/// time order.
const TIMESTAMP: &[BorrowedFormatItem<'static>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6]Z");

fn to_text(t: OffsetDateTime) -> Result<String, CommentError> {
    t.to_offset(time::UtcOffset::UTC)
        .format(TIMESTAMP)
        .map_err(CommentError::infra)
}

fn blob(id: Uuid) -> Vec<u8> {
    id.as_bytes().to_vec()
}

/// Typed reads of one row, by column position.
struct Columns(libsql::Row);

impl Columns {
    fn uuid(&self, column: i32) -> Result<Uuid, CommentError> {
        let bytes: Vec<u8> = self.0.get(column).map_err(CommentError::infra)?;
        Uuid::from_slice(&bytes).map_err(CommentError::infra)
    }
    fn text(&self, column: i32) -> Result<String, CommentError> {
        self.0.get(column).map_err(CommentError::infra)
    }
    fn time(&self, column: i32) -> Result<OffsetDateTime, CommentError> {
        Ok(PrimitiveDateTime::parse(&self.text(column)?, TIMESTAMP)
            .map_err(CommentError::infra)?
            .assume_utc())
    }
}

async fn fetch_all(
    conn: &Connection,
    sql: &str,
    params: impl libsql::params::IntoParams,
) -> Result<Vec<Columns>, CommentError> {
    let mut rows = conn.query(sql, params).await.map_err(CommentError::infra)?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().await.map_err(CommentError::infra)? {
        out.push(Columns(row));
    }
    Ok(out)
}

async fn fetch_one(
    conn: &Connection,
    sql: &str,
    params: impl libsql::params::IntoParams,
) -> Result<Option<Columns>, CommentError> {
    Ok(fetch_all(conn, sql, params).await?.into_iter().next())
}

/// What the list is ordered by: the same value as in the column.
fn position(_: CreationSort, comment: &CommentView) -> (SortKey, Uuid) {
    (SortKey::Time(comment.created_at), comment.id.as_uuid())
}

/// One page of `select`, of the rows for which every condition of `wanted`
/// holds (SQL with a `?` for each of `values`, in order).
async fn fetch_page(
    conn: &Connection,
    select: &str,
    mut wanted: Vec<&'static str>,
    mut values: Vec<Value>,
    page: &SortedRequest<CreationSort>,
) -> Result<Vec<Columns>, CommentError> {
    let (after, direction) = if page.sort().descending {
        ("(created_at, id) < (?, ?)", "DESC")
    } else {
        ("(created_at, id) > (?, ?)", "ASC")
    };
    if let Some(cursor) = page.after() {
        let SortKey::Time(at) = &cursor.key else {
            return Err(CommentError::infra("a list by date with a text cursor"));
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

impl CommentLibsqlRepository {
    pub fn new(db: Arc<libsql::Database>, outbox_wake: Arc<Notify>) -> Self {
        Self { db, outbox_wake }
    }

    fn conn(&self) -> Result<Connection, CommentError> {
        self.db.connect().map_err(CommentError::infra)
    }

    async fn begin(&self) -> Result<Transaction, CommentError> {
        self.conn()?
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await
            .map_err(CommentError::infra)
    }

    /// Commit on `Ok`, roll back on `Err`. Explicit, because dropping a
    /// remote transaction only rolls back on a best-effort background task.
    async fn finish<T>(
        &self,
        tx: Transaction,
        result: Result<T, CommentError>,
    ) -> Result<T, CommentError> {
        match result {
            Ok(done) => {
                tx.commit().await.map_err(CommentError::infra)?;
                self.outbox_wake.notify_waiters();
                Ok(done)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }

    async fn append_outbox(tx: &Transaction, events: &[CommentEvent]) -> Result<(), CommentError> {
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
            .map_err(CommentError::infra)?;
        }
        Ok(())
    }

    /// `BEGIN IMMEDIATE` already holds the lock.
    async fn load(conn: &Connection, id: CommentId) -> Result<Comment, CommentError> {
        fetch_one(
            conn,
            &format!("{SELECT} WHERE id = ?1"),
            [blob(id.as_uuid())],
        )
        .await?
        .ok_or(CommentError::NotFound)
        .and_then(|row| to_comment(&row))
    }

    async fn insert(
        tx: &Transaction,
        comment: &Comment,
        events: &[CommentEvent],
    ) -> Result<(), CommentError> {
        // The write lock is held, so the video cannot go before the commit.
        // Asked here because SQLite ignores `REFERENCES` on a connection that
        // has not turned foreign keys on.
        fetch_one(
            tx,
            "SELECT id FROM videos WHERE id = ?1",
            [blob(comment.video().as_uuid())],
        )
        .await?
        .ok_or(CommentError::VideoUnknown)?;
        tx.execute(
            "INSERT INTO comments (id, video_id, name, text, state, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                blob(comment.id().as_uuid()),
                blob(comment.video().as_uuid()),
                comment.name().as_str(),
                comment.text().as_str(),
                comment.state().as_str(),
                to_text(comment.created_at())?,
                to_text(comment.updated_at())?
            ],
        )
        .await
        .map_err(|e| {
            // Hrana reports SQLite's message; there is no typed code.
            if e.to_string().contains("UNIQUE constraint failed") {
                CommentError::AlreadyExists
            } else {
                CommentError::infra(e)
            }
        })?;
        Self::append_outbox(tx, events).await
    }

    async fn change(
        tx: &Transaction,
        id: CommentId,
        f: CommentUpdateFn<'_>,
    ) -> Result<Comment, CommentError> {
        let mut comment = Self::load(tx, id).await?;
        let events = f(&mut comment)?;
        tx.execute(
            "UPDATE comments SET state = ?1, updated_at = ?2 WHERE id = ?3",
            params![
                comment.state().as_str(),
                to_text(comment.updated_at())?,
                blob(id.as_uuid())
            ],
        )
        .await
        .map_err(CommentError::infra)?;
        Self::append_outbox(tx, &events).await?;
        Ok(comment)
    }

    async fn remove(
        tx: &Transaction,
        id: CommentId,
        f: CommentDeleteFn<'_>,
    ) -> Result<(), CommentError> {
        let events = f(&Self::load(tx, id).await?)?;
        tx.execute("DELETE FROM comments WHERE id = ?1", [blob(id.as_uuid())])
            .await
            .map_err(CommentError::infra)?;
        Self::append_outbox(tx, &events).await
    }
}

const SELECT: &str = "SELECT id, video_id, name, text, state, created_at, updated_at FROM comments";

/// From the columns of `SELECT`.
fn to_comment(row: &Columns) -> Result<Comment, CommentError> {
    Ok(Comment::rehydrate(CommentRecord {
        id: CommentId::from_uuid(row.uuid(0)?),
        video: VideoId::from_uuid(row.uuid(1)?),
        name: CommentName::new(&row.text(2)?).map_err(CommentError::infra)?,
        text: CommentText::new(&row.text(3)?).map_err(CommentError::infra)?,
        state: row.text(4)?.parse()?,
        created_at: row.time(5)?,
        updated_at: row.time(6)?,
    }))
}

#[async_trait]
impl CommentRepository for CommentLibsqlRepository {
    async fn add(&self, comment: &Comment, events: &[CommentEvent]) -> Result<(), CommentError> {
        let tx = self.begin().await?;
        let result = Self::insert(&tx, comment, events).await;
        self.finish(tx, result).await
    }

    async fn update(
        &self,
        id: CommentId,
        actor: &Actor,
        f: CommentUpdateFn<'_>,
    ) -> Result<Comment, CommentError> {
        must_be_admin(actor)?;
        let tx = self.begin().await?;
        let result = Self::change(&tx, id, f).await;
        self.finish(tx, result).await
    }

    async fn delete(
        &self,
        id: CommentId,
        actor: &Actor,
        f: CommentDeleteFn<'_>,
    ) -> Result<(), CommentError> {
        must_be_admin(actor)?;
        let tx = self.begin().await?;
        let result = Self::remove(&tx, id, f).await;
        self.finish(tx, result).await
    }
}

#[async_trait]
impl CommentReadModel for CommentLibsqlRepository {
    async fn visible_to(
        &self,
        viewer: &Viewer,
        state: Option<CommentState>,
        video: Option<VideoId>,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<CommentView, SortedCursor>, CommentError> {
        let (mut wanted, mut values) = (Vec::new(), Vec::new());
        // The rule of `can_view`, before any filter and whatever they are.
        if !viewer.is_admin() {
            wanted.push("state = 'approved'");
        }
        if let Some(state) = state {
            wanted.push("state = ?");
            values.push(state.as_str().into());
        }
        if let Some(video) = video {
            wanted.push("video_id = ?");
            values.push(blob(video.as_uuid()).into());
        }
        let rows = fetch_page(&self.conn()?, SELECT, wanted, values, page).await?;
        let comments = rows
            .iter()
            .map(|row| to_comment(row).map(|comment| CommentView::from(&comment)))
            .collect::<Result<_, _>>()?;
        Ok(page.page(comments, position))
    }

    async fn by_id(&self, id: CommentId, viewer: &Viewer) -> Result<CommentView, CommentError> {
        let comment = Self::load(&self.conn()?, id).await?;
        can_view(viewer, comment.state())?;
        Ok(CommentView::from(&comment))
    }
}
