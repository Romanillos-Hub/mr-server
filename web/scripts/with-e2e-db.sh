#!/usr/bin/env bash
# Run a command (the browser tests) with the databases their four servers
# need, the project's own kind of database, each empty, removed on exit.
#
#   web/scripts/with-e2e-db.sh <name> <command...>
#
# playwright.config.ts reads E2E_DATABASE_URL_MAIN, _FRESH, _SHORT and _STRICT;
# without them (SQLite) each server gets a fresh file under web/.e2e/.
set -euo pipefail
name=${1:?usage: with-e2e-db.sh <name> <command...>}
shift
stop=()
trap 'if [ ${#stop[@]} -gt 0 ]; then docker stop "${stop[@]}" >/dev/null; fi' EXIT

# libsql-server, the open-source server behind Bunny Database: one per
# test server, so the "first run" server starts from an empty database.
libsql() { # <which> <port>
  docker run --rm -d --name "$name-e2e-libsql-$1" -p "127.0.0.1:$2:8080" \
    ghcr.io/tursodatabase/libsql-server:v0.24.33 >/dev/null
  stop+=("$name-e2e-libsql-$1")
}
main_port=${E2E_LIBSQL_MAIN_PORT:-28091}
fresh_port=${E2E_LIBSQL_FRESH_PORT:-28092}
short_port=${E2E_LIBSQL_SHORT_PORT:-28093}
libsql main "$main_port"
libsql fresh "$fresh_port"
libsql short "$short_port"
strict_port=${E2E_LIBSQL_STRICT_PORT:-28094}
libsql strict "$strict_port"
for port in "$main_port" "$fresh_port" "$short_port" "$strict_port"; do
  until curl -sf "http://127.0.0.1:$port/health" >/dev/null; do sleep 0.2; done
done
export E2E_DATABASE_URL_MAIN=http://127.0.0.1:$main_port
export E2E_DATABASE_URL_FRESH=http://127.0.0.1:$fresh_port
export E2E_DATABASE_URL_SHORT=http://127.0.0.1:$short_port
export E2E_DATABASE_URL_STRICT=http://127.0.0.1:$strict_port

"$@"
