//! Configuration: environment variables only, read once at startup into a
//! typed `Config`. Nothing else in the codebase reads the environment.
//!
//! Every variable is optional where the build allows it: with none set the
//! service starts on SQLite at `./data/mr-server.db` (when the SQLite backend
//! is kept; Postgres and libSQL need `DATABASE_URL`) with a generated signing
//! key, and says so at `warn`.
//! A value that is present but invalid is a startup error naming the
//! variable. Every variable is listed in `.env.example`.
use std::{net::SocketAddr, path::PathBuf};

use adapter::storage::S3Config;
use common::{config::Env, rate_limit::RateLimit, telemetry::TelemetryConfig};

use crate::db;
use domain::identity::{Email, Locale, PlainPassword};

pub const SERVICE: &str = "mr-server";

/// `BOOTSTRAP_ADMIN_EMAIL` + `BOOTSTRAP_ADMIN_PASSWORD`, both or neither.
pub struct BootstrapAdminConfig {
    pub email: Email,
    pub password: PlainPassword,
}

/// `SERVE`: which units this process runs, a comma-separated list of
/// `http` and `event`. Unset: both, as one process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Serve {
    /// The HTTP server: API, OAuth, frontend, public site, health, metrics.
    pub http: bool,
    /// The outbox dispatchers that deliver events to their handlers.
    pub event: bool,
}

impl Serve {
    pub const ALL: Self = Self {
        http: true,
        event: true,
    };

    fn parse(raw: Option<&str>) -> Result<Self, String> {
        let Some(raw) = raw else {
            return Ok(Self::ALL);
        };
        let mut serve = Self {
            http: false,
            event: false,
        };
        for unit in raw.split(',').map(str::trim) {
            match unit {
                "http" => serve.http = true,
                "event" => serve.event = true,
                other => {
                    return Err(format!(
                        "SERVE must be a comma-separated list of http and event, got {other:?}"
                    ));
                }
            }
        }
        Ok(serve)
    }
}

pub struct Config {
    /// `SERVE`: the units this process runs.
    pub serve: Serve,
    /// `DATABASE_URL` (+ `DATABASE_AUTH_TOKEN` and `DATABASE_HTTP2` for
    /// libSQL). Holds secrets.
    pub database: db::DbConfig,
    pub http_addr: SocketAddr,
    pub telemetry: TelemetryConfig,
    pub metrics_enabled: bool,
    pub metrics_token: Option<String>,
    pub rate_limit: RateLimit,
    pub auth_rate_limit: RateLimit,
    /// `PUBLIC_WRITE_RATE_LIMIT_*`: what people may write without
    /// signing in. One budget per address for all of it.
    pub public_write_rate_limit: RateLimit,
    /// `false`: `AUTH_ISSUER` is unset and `auth_issuer` is a localhost
    /// default (logged at `warn`; set it in every deployment).
    pub auth_issuer_set: bool,
    pub auth_issuer: String,
    pub auth_audience: String,
    pub auth_signing_key_pem: Option<String>,
    pub default_key_file: PathBuf,
    pub bootstrap_admin: Option<BootstrapAdminConfig>,
    /// `TEST_ACCESS_TOKEN_TTL_SECS`, for tests only (the browser tests'
    /// refresh server): access tokens that expire in a few seconds, so the
    /// refresh flow runs for real. Unset: identity's default (10 minutes).
    /// Never set it in a deployment.
    pub test_access_token_ttl_secs: Option<i64>,
    pub default_locale: Locale,
    pub s3: Option<S3Config>,
    pub default_files_dir: PathBuf,
    /// `UPLOAD_MAX_BYTES`: the largest file a person may upload.
    pub upload_max_bytes: usize,
    pub smtp_url: Option<String>,
    pub mail_from: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// `lookup` is `std::env::var` in `main` and a map in tests.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        // Blank counts as unset, so `FOO=` in a .env file means "default".
        let env = Env::new(&lookup);
        let get = |name: &str| env.get(name);

        let http_addr: SocketAddr =
            env.parse("HTTP_ADDR", "0.0.0.0:8080", "an address like 0.0.0.0:8080")?;
        let metrics_enabled = env.bool("METRICS_ENABLED", true)?;

        let client_ip_header = get("CLIENT_IP_HEADER");
        let rate_limit = RateLimit::from_env_value(
            "RATE_LIMIT_PER_MINUTE",
            get("RATE_LIMIT_PER_MINUTE").as_deref(),
            300,
            client_ip_header.as_deref(),
        )?;
        let auth_rate_limit = RateLimit::from_env_value(
            "AUTH_RATE_LIMIT_PER_MINUTE",
            get("AUTH_RATE_LIMIT_PER_MINUTE").as_deref(),
            10,
            client_ip_header.as_deref(),
        )?;
        let public_write_rate_limit = RateLimit::bucket_from_env(
            "PUBLIC_WRITE_RATE_LIMIT",
            get,
            (3, 180),
            client_ip_header.as_deref(),
        )?;

        let upload_max_bytes = env.positive(
            "UPLOAD_MAX_BYTES",
            common::file::DEFAULT_MAX_UPLOAD_BYTES,
            "bytes",
        )?;

        let test_access_token_ttl_secs =
            test_access_token_ttl(&env, get("TEST_ACCESS_TOKEN_TTL_SECS").is_some())?;

        let auth_issuer = get("AUTH_ISSUER");
        let default_locale = match get("DEFAULT_LOCALE") {
            Some(raw) => Locale::parse(&raw)
                .map_err(|e| format!("DEFAULT_LOCALE must look like `es` or `es-ES`: {e}"))?,
            None => Locale::parse("es").expect("valid locale"),
        };

        // Lines between `db:<backend>:begin` / `db:<backend>:end` markers
        // belong to one backend (script/prune.sh).
        let database_url = get("DATABASE_URL");
        if let Some(url) = &database_url
            && !db::SCHEMES.iter().any(|p| url.starts_with(p))
        {
            // The URL may hold a password: never echo it.
            return Err(format!(
                "DATABASE_URL must start with {}",
                db::SCHEMES.join(", ")
            ));
        }
        let database = db::DbConfig::new(database_url.as_deref());
        let auth_token = get("DATABASE_AUTH_TOKEN");
        let is_libsql = |url: &str| {
            ["libsql://", "https://", "http://"]
                .iter()
                .any(|p| url.starts_with(p))
        };
        if auth_token.is_some() && !database_url.as_deref().is_some_and(is_libsql) {
            return Err(
                "DATABASE_AUTH_TOKEN is set, so DATABASE_URL must be a libSQL URL \
                 (libsql://, https:// or http://)"
                    .into(),
            );
        }
        let database = database
            .with_auth_token(auth_token.as_deref())
            .with_http2(env.bool("DATABASE_HTTP2", true)?);

        Ok(Self {
            serve: Serve::parse(get("SERVE").as_deref())?,
            database,
            http_addr,
            telemetry: TelemetryConfig::from_lookup(SERVICE, &lookup),
            metrics_enabled,
            metrics_token: get("METRICS_TOKEN"),
            rate_limit,
            auth_rate_limit,
            public_write_rate_limit,
            auth_issuer_set: auth_issuer.is_some(),
            auth_issuer: auth_issuer
                .unwrap_or_else(|| format!("http://localhost:{}", http_addr.port())),
            auth_audience: get("AUTH_AUDIENCE").unwrap_or_else(|| SERVICE.to_owned()),
            auth_signing_key_pem: get("AUTH_SIGNING_KEY_PEM"),
            default_key_file: PathBuf::from(format!("./data/{SERVICE}.auth.key")),
            bootstrap_admin: bootstrap_admin(
                get("BOOTSTRAP_ADMIN_EMAIL"),
                env.raw("BOOTSTRAP_ADMIN_PASSWORD"),
            )?,
            test_access_token_ttl_secs,
            default_locale,
            s3: S3Config::from_lookup(&lookup)?,
            default_files_dir: PathBuf::from("./data/files"),
            upload_max_bytes,
            smtp_url: get("SMTP_URL"),
            mail_from: get("MAIL_FROM"),
        })
    }
}

/// Both or neither. The password is taken as given (not trimmed): spaces
/// may be part of it. Errors never contain the values.
fn bootstrap_admin(
    email: Option<String>,
    password: Option<String>,
) -> Result<Option<BootstrapAdminConfig>, String> {
    match (email, password) {
        (None, None) => Ok(None),
        (Some(_), None) => {
            Err("BOOTSTRAP_ADMIN_EMAIL is set, so BOOTSTRAP_ADMIN_PASSWORD is required".into())
        }
        (None, Some(_)) => {
            Err("BOOTSTRAP_ADMIN_PASSWORD is set, so BOOTSTRAP_ADMIN_EMAIL is required".into())
        }
        (Some(email), Some(password)) => Ok(Some(BootstrapAdminConfig {
            email: Email::parse(&email)
                .map_err(|_| "BOOTSTRAP_ADMIN_EMAIL is not a valid email address".to_owned())?,
            password: PlainPassword::parse(password).map_err(|_| {
                format!(
                    "BOOTSTRAP_ADMIN_PASSWORD must be at least {} characters",
                    PlainPassword::MIN_LEN
                )
            })?,
        })),
    }
}

/// `TEST_ACCESS_TOKEN_TTL_SECS`: only ever shorter than the default, since a
/// longer lifetime is not a test tool but a weaker production.
fn test_access_token_ttl<L: Fn(&str) -> Option<String>>(
    env: &Env<L>,
    set: bool,
) -> Result<Option<i64>, String> {
    let max_ttl = app::token_issuer::TokenConfig::default().access_ttl_secs;
    if !set {
        return Ok(None);
    }
    let secs = i64::try_from(env.positive("TEST_ACCESS_TOKEN_TTL_SECS", 1, "seconds")?)
        .map_err(|_| "TEST_ACCESS_TOKEN_TTL_SECS is too large".to_owned())?;
    if secs > max_ttl {
        return Err(format!(
            "TEST_ACCESS_TOKEN_TTL_SECS must be at most {max_ttl} (the default access lifetime): it is for tests only"
        ));
    }
    Ok(Some(secs))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn config(vars: &[(&str, &str)]) -> Result<Config, String> {
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Config::from_lookup(|name| vars.get(name).cloned())
    }

    fn error(vars: &[(&str, &str)]) -> String {
        match config(vars) {
            Ok(_) => panic!("{vars:?} should be rejected"),
            Err(e) => e,
        }
    }

    #[test]
    fn starts_with_nothing_set() {
        let c = config(&[]).unwrap();
        assert_eq!(c.database.url, None);
        assert_eq!(c.http_addr.to_string(), "0.0.0.0:8080");
        assert_eq!(c.auth_issuer, "http://localhost:8080");
        assert!(!c.auth_issuer_set);
        assert_eq!(c.auth_audience, "mr-server");
        assert!(c.bootstrap_admin.is_none());
        assert!(c.metrics_enabled);
        assert!(c.rate_limit.is_enabled() && c.auth_rate_limit.is_enabled());
        assert!(c.public_write_rate_limit.is_enabled());
        assert_eq!(c.default_locale.as_str(), "es");
        assert!(c.s3.is_none());
        assert_eq!(c.upload_max_bytes, 10 * 1024 * 1024);
        assert_eq!(c.test_access_token_ttl_secs, None);
    }

    // scenario: frenar-los-comentarios-abusivos / El cuarto envío seguido se rechaza
    #[test]
    fn three_comments_at_once_then_one_every_three_minutes_unless_told_otherwise() {
        let limit = config(&[]).unwrap().public_write_rate_limit;
        let (client, now) = ([203, 0, 113, 1].into(), std::time::Instant::now());
        let after = |seconds| limit.check(client, now + std::time::Duration::from_secs(seconds));
        for _ in 0..3 {
            assert!(after(0).is_ok());
        }
        assert!(after(0).is_err());
        assert!(after(179).is_err());
        assert!(after(181).is_ok());
        assert!(after(182).is_err());
    }

    #[test]
    fn a_short_access_token_lifetime_is_a_positive_number_of_seconds() {
        let c = config(&[("TEST_ACCESS_TOKEN_TTL_SECS", "4")]).unwrap();
        assert_eq!(c.test_access_token_ttl_secs, Some(4));
        assert_eq!(
            config(&[("TEST_ACCESS_TOKEN_TTL_SECS", "600")])
                .unwrap()
                .test_access_token_ttl_secs,
            Some(600)
        );
        for bad in ["0", "-1", "4s", "601", "86400"] {
            assert!(
                error(&[("TEST_ACCESS_TOKEN_TTL_SECS", bad)])
                    .contains("TEST_ACCESS_TOKEN_TTL_SECS")
            );
        }
    }

    #[test]
    fn the_upload_limit_is_a_positive_number_of_bytes() {
        let c = config(&[("UPLOAD_MAX_BYTES", "1048576")]).unwrap();
        assert_eq!(c.upload_max_bytes, 1_048_576);
        for bad in ["0", "-1", "10MB"] {
            assert!(error(&[("UPLOAD_MAX_BYTES", bad)]).contains("UPLOAD_MAX_BYTES"));
        }
    }

    #[test]
    fn blank_values_mean_unset() {
        let c = config(&[("DATABASE_URL", " "), ("BOOTSTRAP_ADMIN_EMAIL", "")]).unwrap();
        assert!(c.database.url.is_none() && c.bootstrap_admin.is_none());
    }

    #[test]
    fn each_database_url_scheme_of_this_build_is_accepted() {
        for url in [
            "libsql://mr-server-db.lite.bunnydb.net",
            "https://mr-server-db.lite.bunnydb.net",
            "http://127.0.0.1:8080",
        ] {
            let c = config(&[("DATABASE_URL", url)]).unwrap();
            assert_eq!(c.database.url.as_deref(), Some(url));
        }
    }

    #[test]
    fn the_libsql_token_goes_with_a_libsql_url_and_is_never_echoed() {
        let c = config(&[
            ("DATABASE_URL", "libsql://mr-server-db.lite.bunnydb.net"),
            ("DATABASE_AUTH_TOKEN", " tok-secret "),
        ])
        .unwrap();
        assert_eq!(c.database.auth_token.as_deref(), Some("tok-secret"));

        // A local libsql-server needs no token.
        let c = config(&[("DATABASE_URL", "http://127.0.0.1:8080")]).unwrap();
        assert!(c.database.auth_token.is_none());

        // A token with no libSQL URL is a mistake worth stopping for.
        let e = error(&[("DATABASE_AUTH_TOKEN", "tok-secret")]);
        assert!(e.contains("DATABASE_AUTH_TOKEN"), "{e}");
        assert!(!e.contains("tok-secret"), "{e}");
    }

    #[test]
    fn libsql_is_offered_http2_unless_switched_off() {
        assert!(config(&[]).unwrap().database.http2);
        for (value, http2) in [("", true), ("true", true), ("false", false), ("0", false)] {
            let c = config(&[("DATABASE_HTTP2", value)]).unwrap();
            assert_eq!(c.database.http2, http2, "{value:?}");
        }
        assert!(error(&[("DATABASE_HTTP2", "h2")]).contains("DATABASE_HTTP2"));
    }

    #[test]
    fn bootstrap_admin_needs_both_variables() {
        let e = error(&[("BOOTSTRAP_ADMIN_EMAIL", "admin@mr-server.local")]);
        assert!(e.contains("BOOTSTRAP_ADMIN_PASSWORD"), "{e}");
        let e = error(&[("BOOTSTRAP_ADMIN_PASSWORD", "long enough password")]);
        assert!(e.contains("BOOTSTRAP_ADMIN_EMAIL"), "{e}");

        let c = config(&[
            ("BOOTSTRAP_ADMIN_EMAIL", " Admin@Example.Org "),
            ("BOOTSTRAP_ADMIN_PASSWORD", "long enough password"),
        ])
        .unwrap();
        let admin = c.bootstrap_admin.unwrap();
        assert_eq!(admin.email.as_str(), "admin@example.org");
        assert_eq!(admin.password.expose(), "long enough password");
    }

    #[test]
    fn invalid_bootstrap_values_are_named_but_never_echoed() {
        let e = error(&[
            ("BOOTSTRAP_ADMIN_EMAIL", "not-an-email"),
            ("BOOTSTRAP_ADMIN_PASSWORD", "long enough password"),
        ]);
        assert!(
            e.contains("BOOTSTRAP_ADMIN_EMAIL") && !e.contains("not-an-email"),
            "{e}"
        );
        let e = error(&[
            ("BOOTSTRAP_ADMIN_EMAIL", "admin@mr-server.local"),
            ("BOOTSTRAP_ADMIN_PASSWORD", "short-pw"),
        ]);
        assert!(
            e.contains("BOOTSTRAP_ADMIN_PASSWORD") && !e.contains("short-pw"),
            "{e}"
        );
    }

    #[test]
    fn invalid_values_fail_with_the_variable_name() {
        for (name, value) in [
            ("HTTP_ADDR", "eighty"),
            ("METRICS_ENABLED", "yes please"),
            ("RATE_LIMIT_PER_MINUTE", "lots"),
            ("AUTH_RATE_LIMIT_PER_MINUTE", "1.5"),
            ("PUBLIC_WRITE_RATE_LIMIT_BURST", "few"),
            ("PUBLIC_WRITE_RATE_LIMIT_REFILL_SECONDS", "0"),
            ("DEFAULT_LOCALE", "spanish"),
            ("DATABASE_URL", "mysql://user:secret@db/x"),
        ] {
            let e = error(&[(name, value)]);
            assert!(e.contains(name), "{name}: {e}");
            assert!(!e.contains("secret"), "never echo a URL: {e}");
        }
    }

    #[test]
    fn issuer_defaults_to_the_listening_port() {
        let c = config(&[("HTTP_ADDR", "127.0.0.1:9000")]).unwrap();
        assert_eq!(c.auth_issuer, "http://localhost:9000");
        let c = config(&[("AUTH_ISSUER", "https://mr-server.example.org")]).unwrap();
        assert!(c.auth_issuer_set);
        assert_eq!(c.auth_issuer, "https://mr-server.example.org");
    }

    #[test]
    fn serve_names_the_units_and_defaults_to_all() {
        assert_eq!(config(&[]).unwrap().serve, Serve::ALL);
        let http = config(&[("SERVE", "http")]).unwrap().serve;
        assert!(http.http && !http.event);
        let both = config(&[("SERVE", "event, http")]).unwrap().serve;
        assert_eq!(both, Serve::ALL);
        assert!(error(&[("SERVE", "web")]).starts_with("SERVE must be"));
    }
}
