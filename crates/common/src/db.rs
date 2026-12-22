//! Opening a database with its migrations applied, one function per
//! backend: the service's `db::connect` picks one from `DATABASE_URL`, and
//! the adapter contract suites open test databases with the same code. The
//! migrations are `db/migration/{sqlite,postgres}` at the root of the
//! project, embedded at compile time (`sqlx::migrate!`; for libSQL,
//! `libsql_build.rs` and `crate::libsql_migrate`).
//!
//! Lines between `db:<backend>:begin` / `db:<backend>:end` markers belong to
//! one backend: the template's `script/prune.sh` deletes the backends a
//! project does not keep. Keep the markers when editing.
use crate::messaging::BoxError;

/// libSQL over HTTP (`libsql://`, `https://`, or `http://` for a local
/// libsql-server), with the SQLite migrations applied by the libSQL runner.
/// `auth_token` is sent as a bearer token; a local server without auth
/// ignores it.
///
/// `http2`: offer HTTP/2 in the TLS handshake and use what the server picks
/// (`Database::stats().http2`). Without TLS there is nothing to negotiate, so
/// an `http://` server is always spoken to over HTTP/1.1.
pub async fn connect_libsql(
    url: &str,
    auth_token: Option<&str>,
    http2: bool,
) -> Result<std::sync::Arc<libsql::Database>, BoxError> {
    // The fork's defaults: 16 requests in flight, 10 s to wait for a turn,
    // idle TCP connections kept 20 s.
    let db = libsql::Builder::new_remote(url.to_owned(), auth_token.unwrap_or("").to_owned())
        .http2(http2)
        .build()
        .await?;
    super::libsql_migrate::run(&db, super::libsql_migrate::embedded()).await?;
    Ok(std::sync::Arc::new(db))
}
