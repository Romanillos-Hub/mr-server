#!/usr/bin/env bash
# Run a command with the backing service the tests use, a libSQL server
# (libsql-server is the open-source server behind Bunny Database), in a
# throwaway container shared by all tests (they use their own ids) and removed
# on exit. The tests find it through LIBSQL_TEST_URL; without it the libSQL
# cases print a skip notice.
#
#   script/with-services.sh <project-name> <command> [args...]
#
# Used by `just backend-test` and `just coverage`. The port can be moved with
# TEST_LIBSQL_PORT.
set -euo pipefail
name=${1:?usage: with-services.sh <project-name> <command> [args...]}
shift
libsql_port=${TEST_LIBSQL_PORT:-28080}

stop=()
trap 'if [ ${#stop[@]} -gt 0 ]; then docker stop "${stop[@]}" >/dev/null; fi' EXIT
# In memory: the suites commit from many tests at once, and a disk sync per
# commit keeps the single write lock long enough for some to give up.
docker run --rm -d --name "$name-test-libsql" --tmpfs /var/lib/sqld -p "$libsql_port:8080" ghcr.io/tursodatabase/libsql-server:v0.24.33 >/dev/null
stop+=("$name-test-libsql")
until curl -sf "http://127.0.0.1:$libsql_port/health" >/dev/null; do sleep 0.2; done
export LIBSQL_TEST_URL=http://127.0.0.1:$libsql_port

"$@"
