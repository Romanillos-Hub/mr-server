//! libSQL repository and read model (Bunny Database, libsql-server): see
//! `video_libsql_repository.rs`.
use std::sync::Arc;

use async_trait::async_trait;
use libsql::{Connection, Transaction, TransactionBehavior, Value, params};

use time::{
    OffsetDateTime, PrimitiveDateTime, format_description::BorrowedFormatItem,
    macros::format_description,
};

use uuid::Uuid;

use app::{
    io::LinkView,
    query::{CreationSort, LinkReadModel},
};
use common::paginate::{Page, SortKey, SortedCursor, SortedRequest};
use domain::{
    Actor, WebAddress,
    link::{
        Link, LinkContent, LinkDescription, LinkError, LinkIcon, LinkId, LinkKind, LinkName,
        LinkRepository, LinkUpdateFn,
    },
    must_be_admin,
};

pub struct LinkLibsqlRepository {
    db: Arc<libsql::Database>,
}

/// Fixed width (always six fraction digits, always `Z`), so text order is
/// time order.
const TIMESTAMP: &[BorrowedFormatItem<'static>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6]Z");

fn to_text(t: OffsetDateTime) -> Result<String, LinkError> {
    t.to_offset(time::UtcOffset::UTC)
        .format(TIMESTAMP)
        .map_err(LinkError::infra)
}

fn blob(id: Uuid) -> Vec<u8> {
    id.as_bytes().to_vec()
}

/// Typed reads of one row, by column position.
struct Columns(libsql::Row);

impl Columns {
    fn uuid(&self, column: i32) -> Result<Uuid, LinkError> {
        let bytes: Vec<u8> = self.0.get(column).map_err(LinkError::infra)?;
        Uuid::from_slice(&bytes).map_err(LinkError::infra)
    }
    fn text(&self, column: i32) -> Result<String, LinkError> {
        self.0.get(column).map_err(LinkError::infra)
    }
    fn optional_text(&self, column: i32) -> Result<Option<String>, LinkError> {
        self.0.get(column).map_err(LinkError::infra)
    }
    fn time(&self, column: i32) -> Result<OffsetDateTime, LinkError> {
        Ok(PrimitiveDateTime::parse(&self.text(column)?, TIMESTAMP)
            .map_err(LinkError::infra)?
            .assume_utc())
    }
}

async fn fetch_all(
    conn: &Connection,
    sql: &str,
    params: impl libsql::params::IntoParams,
) -> Result<Vec<Columns>, LinkError> {
    let mut rows = conn.query(sql, params).await.map_err(LinkError::infra)?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().await.map_err(LinkError::infra)? {
        out.push(Columns(row));
    }
    Ok(out)
}

async fn fetch_one(
    conn: &Connection,
    sql: &str,
    params: impl libsql::params::IntoParams,
) -> Result<Option<Columns>, LinkError> {
    Ok(fetch_all(conn, sql, params).await?.into_iter().next())
}

/// What the list is ordered by: the same value as in the column.
fn position(_: CreationSort, link: &LinkView) -> (SortKey, Uuid) {
    (SortKey::Time(link.created_at), link.id.as_uuid())
}

/// One page of `select`, of the rows for which every condition of `wanted`
/// holds (SQL with a `?` for each of `values`, in order).
async fn fetch_page(
    conn: &Connection,
    select: &str,
    mut wanted: Vec<&'static str>,
    mut values: Vec<Value>,
    page: &SortedRequest<CreationSort>,
) -> Result<Vec<Columns>, LinkError> {
    let (after, direction) = if page.sort().descending {
        ("(created_at, id) < (?, ?)", "DESC")
    } else {
        ("(created_at, id) > (?, ?)", "ASC")
    };
    if let Some(cursor) = page.after() {
        let SortKey::Time(at) = &cursor.key else {
            return Err(LinkError::infra("a list by date with a text cursor"));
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

impl LinkLibsqlRepository {
    pub fn new(db: Arc<libsql::Database>) -> Self {
        Self { db }
    }

    fn conn(&self) -> Result<Connection, LinkError> {
        self.db.connect().map_err(LinkError::infra)
    }

    async fn begin(&self) -> Result<Transaction, LinkError> {
        self.conn()?
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await
            .map_err(LinkError::infra)
    }

    /// Commit on `Ok`, roll back on `Err`. Explicit, because dropping a
    /// remote transaction only rolls back on a best-effort background task.
    async fn finish<T>(tx: Transaction, result: Result<T, LinkError>) -> Result<T, LinkError> {
        match result {
            Ok(done) => {
                tx.commit().await.map_err(LinkError::infra)?;

                Ok(done)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }

    /// `BEGIN IMMEDIATE` already holds the lock.
    async fn load(conn: &Connection, id: LinkId) -> Result<Link, LinkError> {
        fetch_one(
            conn,
            &format!("{SELECT} WHERE id = ?1"),
            [blob(id.as_uuid())],
        )
        .await?
        .ok_or(LinkError::NotFound)
        .and_then(|row| to_link(&row))
    }

    async fn change(tx: &Transaction, id: LinkId, f: LinkUpdateFn<'_>) -> Result<Link, LinkError> {
        let mut link = Self::load(tx, id).await?;
        f(&mut link)?;
        let content = link.content();
        tx.execute(
            "UPDATE links SET kind = ?1, name = ?2, icon = ?3, href = ?4, description = ?5,
                 updated_at = ?6
             WHERE id = ?7",
            params![
                content.kind.as_str(),
                content.name.as_str(),
                content.icon.as_str(),
                content.href.as_str(),
                content.description.as_ref().map(LinkDescription::as_str),
                to_text(link.updated_at())?,
                blob(id.as_uuid())
            ],
        )
        .await
        .map_err(LinkError::infra)?;
        Ok(link)
    }
}

const SELECT: &str =
    "SELECT id, kind, name, icon, href, description, created_at, updated_at FROM links";

/// From the columns of `SELECT`.
fn to_link(row: &Columns) -> Result<Link, LinkError> {
    let content = LinkContent {
        kind: LinkKind::new(&row.text(1)?).map_err(LinkError::infra)?,
        name: LinkName::new(&row.text(2)?).map_err(LinkError::infra)?,
        icon: LinkIcon::new(&row.text(3)?).map_err(LinkError::infra)?,
        href: WebAddress::new(&row.text(4)?).map_err(LinkError::infra)?,
        description: LinkDescription::optional(&row.optional_text(5)?.unwrap_or_default())
            .map_err(LinkError::infra)?,
    };
    Ok(Link::rehydrate(
        LinkId::from_uuid(row.uuid(0)?),
        content,
        row.time(6)?,
        row.time(7)?,
    ))
}

#[async_trait]
impl LinkRepository for LinkLibsqlRepository {
    async fn add(&self, link: &Link) -> Result<(), LinkError> {
        let content = link.content();
        self.conn()?
            .execute(
                "INSERT INTO links (id, kind, name, icon, href, description, created_at,
                     updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    blob(link.id().as_uuid()),
                    content.kind.as_str(),
                    content.name.as_str(),
                    content.icon.as_str(),
                    content.href.as_str(),
                    content.description.as_ref().map(LinkDescription::as_str),
                    to_text(link.created_at())?,
                    to_text(link.updated_at())?
                ],
            )
            .await
            .map_err(|e| {
                // Hrana reports SQLite's message; there is no typed code.
                if e.to_string().contains("UNIQUE constraint failed") {
                    LinkError::AlreadyExists
                } else {
                    LinkError::infra(e)
                }
            })?;
        Ok(())
    }

    async fn update(
        &self,
        id: LinkId,
        actor: &Actor,
        f: LinkUpdateFn<'_>,
    ) -> Result<Link, LinkError> {
        must_be_admin(actor)?;
        let tx = self.begin().await?;
        let result = Self::change(&tx, id, f).await;
        Self::finish(tx, result).await
    }

    async fn delete(&self, id: LinkId, actor: &Actor) -> Result<(), LinkError> {
        must_be_admin(actor)?;
        let deleted = self
            .conn()?
            .execute("DELETE FROM links WHERE id = ?1", [blob(id.as_uuid())])
            .await
            .map_err(LinkError::infra)?;
        if deleted == 0 {
            return Err(LinkError::NotFound);
        }
        Ok(())
    }
}

#[async_trait]
impl LinkReadModel for LinkLibsqlRepository {
    async fn list(
        &self,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<LinkView, SortedCursor>, LinkError> {
        let rows = fetch_page(&self.conn()?, SELECT, vec![], vec![], page).await?;
        let links = rows
            .iter()
            .map(|row| to_link(row).map(|link| LinkView::from(&link)))
            .collect::<Result<_, _>>()?;
        Ok(page.page(links, position))
    }

    async fn by_id(&self, id: LinkId) -> Result<LinkView, LinkError> {
        let link = Self::load(&self.conn()?, id).await?;
        Ok(LinkView::from(&link))
    }
}
