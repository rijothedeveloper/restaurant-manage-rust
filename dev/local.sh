#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ -d /opt/homebrew/opt/postgresql@18/bin ]; then
    PATH=/opt/homebrew/opt/postgresql@18/bin:$PATH
fi

password() { od -An -N24 -tx1 /dev/urandom | tr -d ' \n'; }
if [ "$1" = db-up ] && [ ! -e .env ]; then
    umask 077
    port=${PGPORT:-5432}
    case "$port" in ''|*[!0-9]*) exit 1;; esac
    (set -C; cat > .env <<EOF
APP_ENV=local
PGPORT=$port
SETUP_DATABASE_URL=postgres://postgres:$(password)@127.0.0.1:$port/postgres?sslmode=disable
MIGRATION_DATABASE_URL=postgres://ls_migrate:$(password)@127.0.0.1:$port/logicshades_dev?sslmode=disable
DATABASE_URL=postgres://ls_app:$(password)@127.0.0.1:$port/logicshades_dev?sslmode=disable
EOF
    )
fi

case "$1" in
check|dev|dev-frontend)
    if ! node -e 'process.exit(process.versions.node.split(".")[0] === "26" ? 0 : 1)' 2>/dev/null; then
        echo "Node.js 26 is required. Install Node.js 26 and run make $1 again." >&2
        exit 1
    fi ;;
esac

install_frontend() {
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL DATABASE_URL
    cd frontend
    if [ ! -x node_modules/.bin/vite ] || [ ! -f node_modules/.package-lock.json ] ||
        [ -n "$(find package-lock.json -newer node_modules/.package-lock.json -print)" ]; then
        exec npm ci
    fi
}

start_frontend() {
    cd frontend
    # Keep the development server independent of caller and database settings.
    exec env -i PATH="$PATH" HOME="$HOME" node node_modules/vite/bin/vite.js
}

if [ "$1" = dev-frontend ]; then
    (install_frontend)
    start_frontend
fi

offline() { echo 'Local PostgreSQL is not running or not reachable. Run make db-up.' >&2; exit 1; }
[ -f .env ] || offline
set -a
. ./.env
set +a
# Only use the generated loopback server, even for test cleanup.
case "$SETUP_DATABASE_URL" in
    postgres://postgres:*@127.0.0.1:"$PGPORT"/postgres?sslmode=disable) ;;
    *) echo 'Invalid SETUP_DATABASE_URL' >&2; exit 1;;
esac
secret() { value=${1#*://*:}; printf %s "${value%%@*}"; }
compose() {
    POSTGRES_PASSWORD="$(secret "$SETUP_DATABASE_URL")" docker compose -f dev/compose.yaml "$@"
}
admin() {
    PGPASSWORD="$(secret "$SETUP_DATABASE_URL")" psql -h 127.0.0.1 -p "$PGPORT" -U postgres -d postgres -Xqw -v ON_ERROR_STOP=1 "$@"
}
privileges() { admin -v db="$1" -f dev/privileges.sql; }
migrate() {
    dump=$1
    set -- db/migrations/*.sql
    if [ ! -f "$1" ]; then
        echo 'No migrations. Nothing to apply.'
    else
        dbmate $dump -e MIGRATION_DATABASE_URL -d db/migrations -s db/schema.sql migrate --strict
    fi
}

start_backend() {
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL
    cd backend
    CORS_ALLOWED_ORIGINS=http://127.0.0.1:5173 PORT=8080 FRONTEND_DIR=/dev/null SQLX_OFFLINE=true exec cargo run --locked
}

stop_dev() {
    trap '' INT TERM HUP
    for group do
        kill -TERM -- "-$group" 2>/dev/null || :
    done
    # Bound shutdown even if a compiler or server ignores TERM.
    sleep 1
    for group do
        kill -KILL -- "-$group" 2>/dev/null || :
    done
    wait
    exit 1
}

case "$1" in
dev-backend) start_backend ;;
dev)
    # Monitor mode gives each command its own group, including descendants.
    # Defer cleanup across each launch until we have the group ID.
    interrupted=no
    trap 'interrupted=yes' INT TERM HUP
    set -m
    install_frontend </dev/null &
    installer=$!
    trap 'stop_dev "$installer"' INT TERM HUP
    [ "$interrupted" = no ] || stop_dev "$installer"
    wait "$installer"

    trap 'interrupted=yes' INT TERM HUP
    start_frontend </dev/null &
    frontend=$!
    start_backend </dev/null &
    backend=$!
    set +m
    trap 'stop_dev "$frontend" "$backend"' INT TERM HUP
    [ "$interrupted" = no ] || stop_dev "$frontend" "$backend"
    while kill -0 "$frontend" 2>/dev/null && kill -0 "$backend" 2>/dev/null; do
        sleep 1
    done
    if kill -0 "$frontend" 2>/dev/null; then
        echo 'Backend ended.' >&2
    else
        echo 'Frontend ended.' >&2
    fi
    stop_dev "$frontend" "$backend" ;;
db-up)
    compose up -d --wait
    APP_PASSWORD="$(secret "$DATABASE_URL")" MIGRATION_PASSWORD="$(secret "$MIGRATION_DATABASE_URL")" \
        admin -f dev/roles.sql 2>/dev/null || { echo 'Role setup failed' >&2; exit 1; }
    privileges logicshades_dev
    ;;
db-down) compose stop ;;
migrate) migrate "" ;;
prepare)
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL
    cd backend
    exec cargo sqlx prepare -- --all-targets --locked
    ;;
seed)
    unset SETUP_DATABASE_URL DATABASE_URL
    cd backend
    SQLX_OFFLINE=true exec cargo run --locked --example seed
    ;;
run)
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL
    (
        unset DATABASE_URL FRONTEND_DIR
        cd frontend
        if [ ! -x node_modules/.bin/vite ] || [ package-lock.json -nt node_modules/.package-lock.json ]; then
            npm ci
        fi
        npm run build
    )
    cd backend
    SQLX_OFFLINE=true exec cargo run --locked
    ;;
check)
    admin -c 'SELECT 1' >/dev/null 2>&1 || offline
    admin <<'SQL'
SELECT format('DROP DATABASE %I WITH (FORCE)', datname) FROM pg_database
WHERE datname ~ '^ls_test_[0-9a-f]{32}$' AND datdba='ls_migrate'::regrole \gexec
DROP DATABASE IF EXISTS logicshades_template WITH (FORCE);
CREATE DATABASE logicshades_template OWNER ls_migrate;
SQL
    privileges logicshades_template
    MIGRATION_DATABASE_URL=${MIGRATION_DATABASE_URL%/*}/logicshades_template?sslmode=disable
    DATABASE_URL=${DATABASE_URL%/*}/logicshades_template?sslmode=disable
    migrate --no-dump-schema
    unset SETUP_DATABASE_URL
    cd backend
    cargo fmt --check
    SQLX_OFFLINE=true cargo clippy --locked --all-targets -- -D warnings
    cargo sqlx prepare --check -- --all-targets --locked
    SQLX_OFFLINE=true cargo test --locked
    cd ..
    snapshots=$(mktemp -d)
    trap 'rm -f "$snapshots/dump" "$snapshots/expected" "$snapshots/actual"; rmdir "$snapshots"' EXIT
    dbmate -e MIGRATION_DATABASE_URL -s "$snapshots/dump" dump
    # Ignore only the server and client build strings in the dump header.
    schema_body() {
        sed '1,/^SET /{
            /^-- Dumped from database version /d
            /^-- Dumped by pg_dump version /d
        }' "$1"
    }
    schema_body db/schema.sql > "$snapshots/expected"
    schema_body "$snapshots/dump" > "$snapshots/actual"
    cmp "$snapshots/expected" "$snapshots/actual"
    unset MIGRATION_DATABASE_URL DATABASE_URL FRONTEND_DIR
    cd frontend
    npm ci
    npm run lint
    npm run typecheck
    npm test
    npm run build
    ;;
copy|drop|disable|enable)
    db=$2
    case "$db" in *[!a-z0-9_]*) exit 1;; esac
    printf '%s\n' "$db" | grep -Eq '^ls_test_[0-9a-f]{32}$' || exit 1
    case "$1" in
        copy)
            admin -c "CREATE DATABASE $db OWNER ls_migrate TEMPLATE logicshades_template"
            privileges "$db" ;;
        drop) admin -c "DROP DATABASE $db WITH (FORCE)" ;;
        disable)
            admin -c "ALTER DATABASE $db ALLOW_CONNECTIONS false"
            admin -Atc "SELECT pg_terminate_backend(pid, 5000) FROM pg_stat_activity WHERE datname='$db'" ;;
        enable) admin -c "ALTER DATABASE $db ALLOW_CONNECTIONS true" ;;
    esac ;;
*) exit 1 ;;
esac
