# MiRomanillos

[![Rust](docs/badges/rust.svg)](rust-toolchain.toml)
![Rust coverage](docs/badges/coverage-rust.svg)
![Web coverage](docs/badges/coverage-web.svg)

The API and the admin behind Romanillos siempre abierto: the QR panels around the village, the videos they lead to, and what people write about them. The mobile app ([mr-app](https://github.com/Romanillos-Hub/mr-app)) reads from here.

A Rust server with a React app embedded in it: one container, on
Bunny Database (libSQL). Made from the RomanillosHub starter
template.

## Run it

```sh
just dev          # http://localhost:5173  (admin@mr-server.local / mr-server-dev-password)
just prod-local   # the production image:  http://localhost:8081
just check && just test
just coverage     # cargo-llvm-cov + vitest, rewrites the badges above
just hooks        # once: every push runs just check
```

`just dev` needs only Docker. The server restarts on every Rust change, and
the app updates in place on every frontend change.

## The first deployment

In this order. Nothing here moves the old addresses until the last step.

1. **Merge to `main`**: `just ship` refuses any other branch.
2. **`just secrets production`**, one line each:
   - `DEPLOY_BUNNY_API_KEY`: the account's key, from bunny's dashboard.
   - `DATABASE_URL` and `DATABASE_AUTH_TOKEN`: leave them empty, step 4 fills
     them in.
   - `AUTH_SIGNING_KEY_PEM`: one line, made with
     `openssl genpkey -algorithm ed25519 | awk '{printf "%s\\n", $0}'`.
   - `METRICS_TOKEN`: this project's own (`openssl rand -hex 32`).
   - `BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD`: the only account
     there will be. Make the password long and random (`openssl rand -base64 30`)
     and keep it in a password manager: **it cannot be changed from the app
     yet**, and changing the variable later does nothing.
3. **`just infra-plan`** and read it: it changes nothing.
4. **`just infra-apply`** creates the database and saves its address and token
   in the secrets file. Commit `deploy/production.secrets.env`.
5. **`just ship production`**. It prints the address bunny gave the app: put
   it in `DEPLOY_URL` (`deploy/production.env`) and commit. Now that the app
   exists, `just infra-apply production --fix-drift` adds the edge rule and the
   settings of its pull zone; `just infra-plan` then has nothing pending.
6. **Import**: `just import-old-data https://<address>` (next section).
7. **`just check-old-addresses https://<address>`**: 35 of 35.
8. **Check that each person is counted by their own address**, below. If
   everybody counted as one, three comments would silence the whole village.
9. **Move the domains, last**: `DEPLOY_HOSTNAMES=api.romanillos.net,admin.romanillos.net`,
   commit, `just infra-apply`, the DNS records it names, their certificates in
   bunny's dashboard, and `just check-old-addresses https://api.romanillos.net`.

For step 8, send 4 comments in a row from one connection and then 1 from
another (a phone without the wifi):

```sh
server=https://<address>
video=$(curl -s "$server/api/videos?page%5Bsize%5D=1" | jq -r '.data[0].id')
send() { # any curl option may follow
  id=cmt_2$(LC_ALL=C tr -dc '2-9A-HJ-NP-Za-km-z' </dev/urandom | head -c 21)
  curl -s -o /dev/null -w '%{http_code}\n' "$server/api/comments" "$@" \
    -H 'content-type: application/vnd.api+json' -d '{"data":{"type":"comments","id":"'"$id"'",
      "attributes":{"name":"Prueba","text":"Prueba"},
      "relationships":{"video":{"data":{"type":"videos","id":"'"$video"'"}}}}}'
}
for n in 1 2 3 4; do send; done    # 201 201 201 429
send                               # from the other connection: 201
```

Wait ten minutes, so that the first connection may send three again, and
repeat it with an address made up each time. The answers must be the same
(201 201 201 429, and 201); a fourth 201 means anyone can dodge the limit:

```sh
for n in 1 2 3 4; do send -H "X-Forwarded-For: 198.51.100.$n"; done
```

If a check fails, do not move the domains. The server logs a warning when it
finds no address in the header. The test comments are pending, so nobody
sees them; delete them in the admin.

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
and only written over with `--overwrite`, and nothing is deleted. The QR code
of a video that is there is not written over even then, because a panel with
it may be on a wall: it stays listed, and `--overwrite --overwrite-qr-codes`
writes it too. It ends by reading everything back, and exits with an error if
any field differs.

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
| `crates/domain/src/` | one module per entity: `video.rs` (the entity) + `video/factory.rs`, `video/update.rs`, a file per value object, events, errors, repository | hub-backend |
| `crates/app/src/` | `command/` and `query/` (one file per operation, named as the API names it: `get_video.rs`, `list_videos.rs`...), `io/` (what they return), outbound ports (`password_hasher.rs`, `random_bytes.rs`...); tests in `tests/it/` over the memory adapters | hub-backend |
| `crates/adapter/src/` | outputs grouped by entity or capability, one file per implementation: `video/video_libsql_repository.rs`, `identity/`, `token_signer_ed25519.rs`... | hub-backend |
| `crates/port/src/` | inputs: `http/<entity>/<operation>.rs` (`http/video/add_video.rs`...); event handlers would go in `event/` | hub-backend |
| `crates/service/src/` | the composition root: config, `db.rs` (the `DATABASE_URL` rule), adapters, app, units | hub-backend |
| `db/migration/` | the database migrations (SQLite's, which libSQL runs) | hub-backend |
| `features/`, `docs/domain.md` | acceptance criteria, domain model | hub-backend |
| `web/` | the app | hub-frontend |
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
with `deploy/bunny.toml`, and fill in the database's address and token in the
secrets file; settings that differ on what is already there are
changed only with `just infra-apply production --fix-drift`.

## License

[GPL-3.0](LICENSE).
