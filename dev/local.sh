#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ -d /opt/homebrew/opt/postgresql@18/bin ]; then
    PATH=/opt/homebrew/opt/postgresql@18/bin:$PATH
fi

settings_error() {
    echo "$1. See README, Local database settings." >&2
    exit 1
}

check_port() {
    case "$1" in
        ''|0*|*[!0123456789]*|??????*) settings_error 'Invalid PGPORT' ;;
    esac
    [ "$1" -le 65535 ] || settings_error 'Invalid PGPORT'
}

check_address() {
    key=$1
    prefix="postgres://$2:"
    suffix="@127.0.0.1:$PGPORT/$3?sslmode=disable"
    part=${4#"$prefix"}
    part=${part%"$suffix"}
    case "$part" in *[!0123456789abcdef]*) settings_error "Invalid $key" ;; esac
    [ "${#part}" = 48 ] && [ "$4" = "$prefix$part$suffix" ] ||
        settings_error "Invalid $key"
}

read_settings() {
    line_no=0
    seen=' '
    cr=$(printf '\r')
    while IFS= read -r line || [ -n "$line" ]; do
        line_no=$((line_no + 1))
        case "$line" in
            *' '*|*'	'*|*"$cr"*) settings_error "Line $line_no: space, tab or carriage return" ;;
            ''|'#'*) continue ;;
            *=*) name=${line%%=*}; value=${line#*=} ;;
            *) settings_error "Line $line_no: expected NAME=value" ;;
        esac
        case "$name" in
            APP_ENV|PGPORT|SETUP_DATABASE_URL|MIGRATION_DATABASE_URL|DATABASE_URL|PORT|\
            DB_POOL_MAX|DB_ACQUIRE_TIMEOUT_MS|HEALTH_TIMEOUT_MS|LOG_LEVEL|\
            PUBLIC_RATE_LIMIT_REQUESTS|PUBLIC_RATE_LIMIT_WINDOW_MS|RATE_LIMIT_MAX_ADDRESSES|\
            FRONTEND_DIR|CORS_ALLOWED_ORIGINS|SESSION_IDLE_SECONDS|SESSION_MAX_SECONDS|\
            SESSION_RATE_LIMIT_REQUESTS|SESSION_RATE_LIMIT_WINDOW_MS|REQUEST_BODY_MAX_BYTES|PRIVATE_LINK_KEY|CART_MAX_LINES|CART_LINE_MAX_QUANTITY) ;;
            *) settings_error "Line $line_no: unknown setting, check the list" ;;
        esac
        case "$seen" in *" $name "*) settings_error "Line $line_no: duplicate $name" ;; esac
        seen="$seen$name "
        case "$value" in
            *'"'*|*"'"*|*'$'*|*'`'*|*'\'*) settings_error "Line $line_no: forbidden character in $name" ;;
        esac
        if [ "$name" = PGPORT ]; then PGPORT=$value; else export "$name=$value"; fi
    done < .env
    for required in PGPORT SETUP_DATABASE_URL MIGRATION_DATABASE_URL DATABASE_URL; do
        case "$seen" in *" $required "*) ;; *) settings_error "Missing $required" ;; esac
    done
    check_port "$PGPORT"
    check_address SETUP_DATABASE_URL postgres postgres "$SETUP_DATABASE_URL"
    check_address MIGRATION_DATABASE_URL ls_migrate logicshades_dev "$MIGRATION_DATABASE_URL"
    check_address DATABASE_URL ls_app logicshades_dev "$DATABASE_URL"
}

password() { od -An -N24 -tx1 /dev/urandom | tr -d ' \n'; }
if [ "$1" = db-up ] && [ ! -e .env ]; then
    umask 077
    port=${PGPORT:-5432}
    check_port "$port"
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
check|dev|dev-frontend|run)
    if ! node -e 'process.exit(process.versions.node.split(".")[0] === "26" ? 0 : 1)' 2>/dev/null; then
        echo "Node.js 26 is required. Install Node.js 26 and run make $1 again." >&2
        exit 1
    fi ;;
esac

order=order.logicshades.test
api=api.logicshades.test
tls_dir=$HOME/.config/logicshades/dev-tls
fail() { echo "$1" >&2; exit 1; }

check_files() {
    [ -f "$1/$2.pem" ] && [ ! -L "$1/$2.pem" ] || fail "Missing certificate for $2. Run make certs."
    [ -f "$1/$2-key.pem" ] && [ ! -L "$1/$2-key.pem" ] || fail "Missing key for $2. Run make certs."
    [ "$(/usr/bin/stat -f '%Lp' "$1/$2-key.pem" 2>/dev/null)" = 600 ] ||
        fail "Protect the key for $2 with mode 600 or run make certs."
}

check_certificate() {
    cert=$1/$2.pem
    details=$(/usr/bin/openssl x509 -in "$cert" -noout -text 2>/dev/null) ||
        fail "Cannot read certificate for $2. Run make certs."
    # macOS LibreSSL prints the entire SAN list on one line. Compare literally.
    printf '%s\n' "$details" | awk -v name="$2" '
        /X509v3 Subject Alternative Name:/ {
            count++; getline; sub(/^[[:space:]]+/, ""); valid = ($0 == "DNS:" name)
        }
        END { exit !(count == 1 && valid) }
    ' || fail "Certificate must name only $2. Run make certs."
    /usr/bin/openssl x509 -in "$cert" -noout -checkend 0 >/dev/null 2>&1 ||
        fail "Expired certificate for $2. Run make certs."
    public=$(/usr/bin/openssl x509 -in "$cert" -noout -pubkey 2>/dev/null) &&
        actual=$(/usr/bin/openssl pkey -in "$1/$2-key.pem" -passin pass: -pubout 2>/dev/null) &&
        [ -n "$actual" ] && [ "$actual" = "$public" ] ||
        fail "Invalid or mismatched key for $2. Run make certs."
    /usr/bin/openssl x509 -in "$cert" -noout -checkend 2592000 >/dev/null 2>&1 ||
        echo "Certificate for $2 expires in fewer than 30 days. Run make certs." >&2
}

check_hosts() {
    for name do check_files "$tls_dir" "$name"; done
    for name do check_certificate "$tls_dir" "$name"; done
    for name do
        addresses=$(/usr/bin/dscacheutil -q host -a name "$name" 2>/dev/null) &&
            printf '%s\n' "$addresses" | awk '
                /^(ip_address|ipv6_address):/ { seen++; if (NF != 2 || $2 != "127.0.0.1") bad=1 }
                END { exit !(seen && !bad) }
            ' || fail "Set the hosts entry for $name to 127.0.0.1 only."
    done
}

make_certs() {
    umask 077
    export CAROOT="$HOME/.config/logicshades/mkcert" TRUST_STORES=system
    setup='Install mkcert, create and trust the dedicated authority as described in the README, then run make certs.'
    command -v mkcert >/dev/null || fail "$setup"
    root=$(mkcert -CAROOT 2>/dev/null) && [ "$root" = "$CAROOT" ] &&
        [ -f "$root/rootCA.pem" ] || fail "$setup"
    [ -f "$root/rootCA-key.pem" ] ||
        fail 'The signing key is away. Put it back to renew, then run make certs.'

    [ ! -L "$tls_dir" ] || fail 'Remove the symbolic link at ~/.config/logicshades/dev-tls/ first.'
    if [ -e "$tls_dir" ]; then
        [ -d "$tls_dir" ] && [ -r "$tls_dir" ] && [ -x "$tls_dir" ] ||
            fail 'Check ~/.config/logicshades/dev-tls/ and retry make certs.'
        # Renewal may replace only the four managed files.
        for file in "$tls_dir"/* "$tls_dir"/.[!.]* "$tls_dir"/..?*; do
            [ -e "$file" ] || [ -L "$file" ] || continue
            case "${file##*/}" in
                "$order.pem"|"$order-key.pem"|"$api.pem"|"$api-key.pem")
                    if [ -f "$file" ] && [ ! -L "$file" ]; then continue; fi ;;
            esac
            fail 'Move unrelated files out of ~/.config/logicshades/dev-tls/ before renewal.'
        done
    fi

    # A private sibling also serializes renewals. Never discard an interrupted backup.
    stage=$tls_dir.renew
    mkdir "$stage" 2>/dev/null || fail 'Check for a running or interrupted make certs.'
    trap 'rm -rf "$stage/new"; rmdir "$stage" 2>/dev/null || :' EXIT
    trap 'exit 1' INT TERM HUP
    mkdir "$stage/new" 2>/dev/null || fail 'Check folder permissions and retry make certs.'
    for name in "$order" "$api"; do
        result=$(mkcert -cert-file "$stage/new/$name.pem" -key-file "$stage/new/$name-key.pem" "$name" 2>&1) ||
            fail "Cannot issue certificate for $name. Check the authority and retry make certs."
        case "$result" in *"not installed"*|*"not trusted"*) echo 'The local authority is not trusted. See the README.' >&2;; esac
        chmod 600 "$stage/new/$name-key.pem" 2>/dev/null || fail "Cannot protect the key for $name. Retry make certs."
        check_files "$stage/new" "$name"
        check_certificate "$stage/new" "$name"
        expiry=$(/usr/bin/openssl x509 -in "$stage/new/$name.pem" -noout -enddate)
        echo "$name expires ${expiry#*=}"
    done
    # Defer interrupts during the two renames. Roll back if publishing fails.
    trap '' INT TERM HUP
    if [ -e "$tls_dir" ]; then
        mv "$tls_dir" "$stage/old" 2>/dev/null || fail 'Cannot back up certificates. Check permissions.'
    fi
    if ! mv "$stage/new" "$tls_dir" 2>/dev/null; then
        if [ -d "$stage/old" ]; then
            mv "$stage/old" "$tls_dir" 2>/dev/null ||
                fail 'Restore the backup from ~/.config/logicshades/dev-tls.renew/old before retrying.'
        fi
        fail 'Cannot publish certificates. Check permissions and retry make certs.'
    fi
    if [ -d "$stage/old" ]; then
        for name in "$order" "$api"; do
            rm -f "$stage/old/$name.pem" "$stage/old/$name-key.pem" 2>/dev/null
        done
        rmdir "$stage/old" 2>/dev/null
    fi
}

if [ "$1" = certs ]; then
    make_certs
    exit
fi

install_frontend() {
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL DATABASE_URL PRIVATE_LINK_KEY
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
    check_hosts "$order"
    (install_frontend)
    start_frontend
fi

offline() { echo 'Local PostgreSQL is not running or not reachable. Run make db-up.' >&2; exit 1; }
[ -f .env ] || offline
# Enumerate names directly, including future libpq options. An environment
# entry that sh cannot unset must not reach a database client either.
pg_names=$(LC_ALL=C awk 'BEGIN {
    for (name in ENVIRON) if (name ~ /^PG/) {
        if (name ~ /[^A-Za-z0-9_]/) exit 1
        print name
    }
}') || settings_error 'Cannot clear inherited PG variables'
for pg_name in $pg_names; do unset "$pg_name"; done
unset PSQLRC
read_settings

secret() { value=${1#*://*:}; printf %s "${value%%@*}"; }
compose() {
    COMPOSE_DISABLE_ENV_FILE=1 PGPORT="$PGPORT" \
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
        dbmate --env-file /dev/null $dump -e MIGRATION_DATABASE_URL -d db/migrations -s db/schema.sql migrate --strict
    fi
}

case "$1" in
dev|dev-backend|run)
    unset CAROOT TRUST_STORES TLS_CERT_FILE TLS_KEY_FILE
    if [ "$1" = dev ]; then check_hosts "$order" "$api"; else check_hosts "$api"; fi ;;
esac

serve_backend() {
    export TLS_CERT_FILE="$tls_dir/$api.pem" TLS_KEY_FILE="$tls_dir/$api-key.pem"
    echo "API https://$api:8080"
    cd backend
    SQLX_OFFLINE=true exec cargo run --locked --example development
}

start_backend() {
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL
    export CORS_ALLOWED_ORIGINS="https://$order:5173" PORT=8080 FRONTEND_DIR=/dev/null
    serve_backend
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
    case "$seen" in
        *" PRIVATE_LINK_KEY "*)
            case "$PRIVATE_LINK_KEY" in *[!0123456789abcdef]*) settings_error 'Invalid PRIVATE_LINK_KEY' ;; esac
            [ "${#PRIVATE_LINK_KEY}" = 64 ] || settings_error 'Invalid PRIVATE_LINK_KEY' ;;
        *)
            mode=$(/usr/bin/stat -f '%Lp' .env) || settings_error 'Cannot check .env permissions'
            case "$mode" in
                *[4567]?|*?[4567]) settings_error 'Others can read .env. Protect it before adding PRIVATE_LINK_KEY' ;;
            esac
            # macOS ACLs can grant file reads independently of the mode bits.
            acl=$(LC_ALL=C /bin/ls -ldne .env) || settings_error 'Cannot check .env permissions'
            while IFS= read -r entry; do
                case "$entry" in
                    *" allow "*)
                        case ",${entry##* }," in
                            *,read,*) settings_error 'Others can read .env. Protect it before adding PRIVATE_LINK_KEY' ;;
                        esac ;;
                esac
            done <<EOF
$acl
EOF
            new_key=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
            [ "${#new_key}" = 64 ] || settings_error 'Cannot generate PRIVATE_LINK_KEY'
            sep=''
            last=$(tail -c 1 .env) || settings_error 'Cannot check .env ending'
            if [ -n "$last" ]; then sep='
'; fi
            printf '%sPRIVATE_LINK_KEY=%s\n' "$sep" "$new_key" >> .env ;;
    esac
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
    exec cargo sqlx prepare --no-dotenv -- --all-targets --locked
    ;;
seed)
    unset SETUP_DATABASE_URL DATABASE_URL
    cd backend
    SQLX_OFFLINE=true exec cargo run --locked --example seed
    ;;
run)
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL
    (
        unset DATABASE_URL FRONTEND_DIR PRIVATE_LINK_KEY
        cd frontend
        if [ ! -x node_modules/.bin/vite ] || [ package-lock.json -nt node_modules/.package-lock.json ]; then
            npm ci
        fi
        npm run build
    )
    unset CORS_ALLOWED_ORIGINS
    export PORT=8080 FRONTEND_DIR=../frontend/dist
    serve_backend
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
    cargo sqlx prepare --no-dotenv --check -- --all-targets --locked
    SQLX_OFFLINE=true cargo test --locked
    cd ..
    snapshots=$(mktemp -d)
    trap 'rm -f "$snapshots/dump" "$snapshots/expected" "$snapshots/actual"; rmdir "$snapshots"' EXIT
    dbmate --env-file /dev/null -e MIGRATION_DATABASE_URL -s "$snapshots/dump" dump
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
    unset MIGRATION_DATABASE_URL DATABASE_URL FRONTEND_DIR PRIVATE_LINK_KEY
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
