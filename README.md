# MiRomanillos

[![Rust](docs/badges/rust.svg)](rust-toolchain.toml)
![Rust coverage](docs/badges/coverage-rust.svg)
![Web coverage](docs/badges/coverage-web.svg)

The API and the admin behind Romanillos siempre abierto: the QR panels around the village, the videos they lead to, and what people write about them. The mobile app ([mr-app](https://github.com/Romanillos-Hub/mr-app)) reads from here.

A Rust server with a React app embedded in it: one container, on
Bunny Database (libSQL). Made from the RomanillosHub starter
template; the "notes" and "files" features are its examples, replaced as the
first real stories are built.

## Run it

```sh
just dev          # http://localhost:5173  (admin@mr-server.local / mr-server-dev-password)
just prod-local   # the production image:  http://localhost:8081
just check && just test
just coverage     # cargo-llvm-cov + vitest, rewrites the badges above
just hooks        # once: every push runs just check
```

`just dev` needs only Docker. The server restarts on every Rust change, and
the app updates in place on every frontend change. Emails land in Mailpit at
<http://localhost:8025>.

## The old data and its addresses

The videos and links of the old API come in through this server's own API.
The admin's email and password are read from the environment, never from an
argument, and are only sent over `https` (or to localhost).

```sh
read -rp 'Admin email: ' IMPORT_ADMIN_EMAIL
read -rsp 'Password: ' IMPORT_ADMIN_PASSWORD
export IMPORT_ADMIN_EMAIL IMPORT_ADMIN_PASSWORD
just import-old-data https://<server> --dry-run    # says what it would do
just import-old-data https://<server>
just check-old-addresses https://<server>
```

`import-old-data` reads `script/qr-baseline.json`, the old API's answers of
its last recorded day, or the old API itself with
`--from https://api.romanillos.net` (only read). It can be run again: what is
equal is left alone, what differs (an admin may have corrected it) is listed
and only written over with `--overwrite`, and nothing is deleted. It ends by
reading everything back, and exits with an error if any field differs.

`check-old-addresses` asks for the 35 recorded addresses, the printed QR
codes among them, with `GET` only. It compares with the old data, so a title
corrected afterwards shows as a failure. `--host api.romanillos.net` asks a
server before the name points at it, and `--old` expects the old API's own
answers, to confirm a rollback:
`just check-old-addresses https://api.romanillos.net --old`.

## Where things are

| Path | What | Conventions |
|---|---|---|
| `api/openapi/` | the HTTP contract, one file per resource; `component/` holds what they share (security, parameters, ids, errors) | hub-backend |
| `crates/` | one crate per layer: `common`, `domain`, `app`, `adapter`, `port`, and `service` (the binary) | hub-backend |
| `crates/domain/src/` | one module per entity: `note.rs` (the entity) + `note/factory.rs`, `note/update.rs`, a file per value object, events, errors, repository | hub-backend |
| `crates/app/src/` | `command/` and `query/` (one file per operation, named as the API names it: `get_note.rs`, `list_notes.rs`...), `io/` (what they return), outbound ports (`storage.rs`, `password_hasher.rs`...); tests in `tests/it/`, one per operation, over the memory adapters | hub-backend |
| `crates/adapter/src/` | outputs grouped by entity or capability, one file per implementation: `note/note_sqlite_repository.rs`, `identity/`, `mailer/`, `storage/`, `token_signer_ed25519.rs`... | hub-backend |
| `crates/port/src/` | inputs: `http/<entity>/<operation>.rs` (`http/note/write_note.rs`...), `event/`, `site/` | hub-backend |
| `crates/service/src/` | the composition root: config, `db.rs` (the `DATABASE_URL` rule), adapters, app, units | hub-backend |
| `db/migration/` | SQLite and Postgres migrations | hub-backend |
| `features/`, `docs/domain.md` | acceptance criteria, domain model | hub-backend |
| `web/` | the app | hub-frontend |
| `site/` | the public site's content and templates (`--kind site`) | hub-backend |
| `brand/` | copy of the hub brand | hub-brand |
| `docker/Dockerfile`, `deploy/` | image, `just ship`, targets, `bunny.toml` (desired bunny.net state), backups | hub-devops |
| `compose.yaml`, `dev/`, `docker/dev_*.Dockerfile`, `compose.prod.yaml` | local environments | hub-starter |
| `script/` | feature, toolchain and coverage checks, test services, `bunny-apply.py`, the import of the old data and the check of its addresses | hub-devops |
| `.githooks/`, `deny.toml`, `rustfmt.toml` | pre-push gate, dependency policy, formatting | hub-devops |
| `docs/badges/` | the README badges (rewritten by `just coverage`) | hub-devops |

Every setting is an environment variable, listed in `.env.example`.

No file or folder inside a crate is named `helper`, `util(s)`, `shared`,
`misc`, `tool`, `common`, `wire` or `types` (the `common` crate itself is
the one exception): each is named after what it holds, one file per
concept, `<entity>_<tech>_<role>.rs` when that is what it takes, and the
type inside is the file name in CamelCase.

## Contributing

See `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` and `SECURITY.md`. There is no
hosted CI: `just check && just test` is it, and `just ship` runs both.
`just rollback` goes back to the version shipped before, keeping every row
written since; it refuses across a migration that version cannot run on
(marked `-- rollback: blocks`, which `just check` asks for).
`just infra-plan` and `just infra-apply` bring the bunny.net account in line
with `deploy/bunny.toml`.

## License

[GPL-3.0](LICENSE).
