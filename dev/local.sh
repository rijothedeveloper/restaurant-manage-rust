#!/bin/sh
set -eu
# Assigning an inherited variable preserves its export flag. Clear the
# settings parser and generator scratch names before they hold secrets.
unset TICK_SECRET line value new_key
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
            SESSION_RATE_LIMIT_REQUESTS|SESSION_RATE_LIMIT_WINDOW_MS|REQUEST_BODY_MAX_BYTES|PRIVATE_LINK_KEY|TICK_SECRET|CART_MAX_LINES|CART_LINE_MAX_QUANTITY|CONFIRMATION_ADDRESS_LIMIT|CONFIRMATION_NUMBER_LIMIT|CONFIRMATION_LIMIT_WINDOW_MS|CONFIRMATION_RESPONSE_BUDGET_MS) ;;
            *) settings_error "Line $line_no: unknown setting, check the list" ;;
        esac
        case "$seen" in *" $name "*) settings_error "Line $line_no: duplicate $name" ;; esac
        seen="$seen$name "
        case "$value" in
            *'"'*|*"'"*|*'$'*|*'`'*|*'\'*) settings_error "Line $line_no: forbidden character in $name" ;;
        esac
        case "$name" in
            PGPORT) PGPORT=$value ;;
            TICK_SECRET)
                case "$value" in *[!0123456789abcdef]*) settings_error 'Invalid TICK_SECRET' ;; esac
                [ "${#value}" = 64 ] || settings_error 'Invalid TICK_SECRET'
                TICK_SECRET=$value ;;
            *) export "$name=$value" ;;
        esac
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
node_major=26
case "$1" in
check|dev|dev-frontend|run)
    if ! node -e "process.exit(process.versions.node.split('.')[0] === '$node_major' ? 0 : 1)" 2>/dev/null; then
        echo "Node.js $node_major is required. Install Node.js $node_major and run make $1 again." >&2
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
    check_names "$@"
}

check_names() {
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
    if ! mkdir "$stage" 2>/dev/null; then
        if [ -d "$stage/old" ] && [ ! -e "$tls_dir" ]; then
            fail 'Restore the backup from ~/.config/logicshades/dev-tls.renew/old before retrying.'
        fi
        fail 'Check for a running or interrupted make certs.'
    fi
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
case "$1" in
    doctor) ;;
    db-up) [ ! -e .env ] || [ -f .env ] || offline ;;
    *) [ -f .env ] || offline ;;
esac

need() {
    for tool do
        command -v "$tool" >/dev/null 2>&1 || fail "Missing $tool. Run make doctor."
    done
}

fresh=no
if [ "$1" = db-up ] && [ ! -e .env ]; then
    port=${PGPORT:-5432}
    check_port "$port"
    fresh=yes
fi

# Enumerate names directly, including future libpq options. An environment
# entry that sh cannot unset must not reach a database client either.
pg_safe=yes
pg_names=$(LC_ALL=C awk 'BEGIN {
    for (name in ENVIRON) if (name ~ /^PG/) {
        if (name ~ /[^A-Za-z0-9_]/) exit 1
        print name
    }
}') || {
    [ "$1" = doctor ] || settings_error 'Cannot clear inherited PG variables'
    pg_safe=no
}
for pg_name in $pg_names; do unset "$pg_name"; done
unset PSQLRC

check_private() {
    mode=$(/usr/bin/stat -f '%Lp' .env) || settings_error 'Cannot check .env permissions'
    case "$mode" in
        *[4567]?|*?[4567]) settings_error "Others can read .env. Protect it before adding ${1:-PRIVATE_LINK_KEY}" ;;
    esac
    # macOS ACLs can grant file reads independently of the mode bits.
    acl=$(LC_ALL=C /bin/ls -ldne .env) || settings_error 'Cannot check .env permissions'
    printf '%s\n' "$acl" | while IFS= read -r entry; do
        case "$entry" in
            *" allow "*)
                case ",${entry##* }," in
                    *,read,*) settings_error "Others can read .env. Protect it before adding ${1:-PRIVATE_LINK_KEY}" ;;
                esac ;;
        esac
    done || exit 1
}

# A read-only query must work even before the settings file exists.
project_status() (
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL DATABASE_URL PRIVATE_LINK_KEY \
        POSTGRES_PASSWORD APP_PASSWORD MIGRATION_PASSWORD
    project=${COMPOSE_PROJECT_NAME:-}
    if [ -z "$project" ]; then
        project=$(awk '/^name: / { print $2 }' dev/compose.yaml)
        [ -n "$project" ] || fail 'Cannot determine the Compose project name.'
    fi
    rows=$(docker ps -a --filter "label=com.docker.compose.project=$project" \
        --format '{{.Status}}|{{.Label "com.docker.compose.project.working_dir"}}') || exit 1
    if [ -z "$rows" ]; then echo 'No container yet.'; exit 0; fi
    printf '%s\n' "$rows" | while IFS= read -r row; do
        folder=${row#*|}
        if [ ! "$folder" -ef dev ]; then
            fail "Compose project $project belongs to ${folder:-an unlabelled folder}. Set COMPOSE_PROJECT_NAME and PGPORT for a separate database."
        fi
    done || exit 1
    printf '%s\n' "$rows" | cut -d '|' -f 1 | paste -sd ' ' -
)

guard_project() {
    project_status >/dev/null || exit 1
}

# Read-only diagnostics. Keep probes that load settings or can exit in subshells.
report() {
    printf '%s: %s - %s\n' "$1" "$2" "$3"
    if [ "$1" = failed ]; then result=1; fi
    if [ -z "$next" ]; then next=${4:-}; fi
}

presence() {
    if command -v "$1" >/dev/null 2>&1; then
        report passed "$1" installed
    else
        report failed "$1" missing "Install $1."
    fi
}

version() {
    if [ -z "$2" ]; then
        report failed "$1" "missing or unreadable, expected $3" "Install $1 $3."
    elif [ "$2" = "$3" ]; then
        report passed "$1" "$2"
    else
        report "$4" "$1" "found $2, expected $3" "Install $1 $3."
    fi
}

doctor_docker() {
    docker_ok=no
    if [ "$pg_safe" = no ]; then
        report failed Docker 'Cannot clear inherited PG variables' 'Clear inherited PG variables.'
    elif [ -n "${DOCKER_HOST:-}" ] && [ "${DOCKER_HOST#unix://}" = "$DOCKER_HOST" ]; then
        report failed Docker 'local socket required' 'Select a local Docker context.'
    elif ! command -v docker >/dev/null 2>&1; then
        report failed Docker missing 'Install Docker Desktop.'
    elif ! endpoint=$(docker context inspect --format '{{.Endpoints.docker.Host}}' 2>/dev/null); then
        report failed Docker 'cannot inspect context' 'Check Docker Desktop.'
    elif [ "${endpoint#unix://}" = "$endpoint" ]; then
        report failed Docker 'local socket required' 'Select a local Docker context.'
    elif ! docker version --format '{{.Server.Version}}' >/dev/null 2>&1; then
        report failed Docker 'daemon unavailable' 'Start Docker Desktop.'
    elif ! found=$(docker compose version --short 2>/dev/null); then
        report failed Docker 'Compose missing' 'Install Docker Compose.'
    else
        docker_ok=yes
        report passed Docker 'daemon and Compose available'
        if printf '%s\n' "${found#v}" | awk -F. -v floor="$compose_min" '
            BEGIN { split(floor, f, ".") }
            { for(i=1;i<=3;i++) if ($i+0 != f[i]+0) exit ($i+0 < f[i]+0) }
        '; then
            report passed Compose "$found"
        else
            report warning Compose "$found below lowest verified $compose_min" 'Update Docker Compose.'
        fi
        return
    fi
    report 'not checked' Compose 'Docker unavailable'
}

doctor_rust() {
    pinned=$(awk -F'"' '/^channel = / {print $2}' rust-toolchain.toml)
    if ! command -v cargo >/dev/null 2>&1; then
        report failed Rust "Cargo missing, expected $pinned" "Install Rust $pinned with Cargo."
        return
    fi
    compiler=rustc
    builder=cargo
    rust_home=${RUSTUP_HOME:-$HOME/.rustup}
    if [ ! -d "$rust_home/toolchains" ]; then
        # Linked proxies can create RUSTUP_HOME even when rustup is off PATH.
        if command -v rustup >/dev/null 2>&1 ||
            [ "$(command -v rustc)" -ef "$(command -v cargo)" ]; then
            report failed Rust "missing toolchain $pinned" "Install Rust $pinned with Cargo."
            return
        fi
        # A lone or copied proxy must also fail without creating a directory.
        # Native binaries ignore RUSTUP_HOME.
        rust_home=/dev/null
    elif command -v rustup >/dev/null 2>&1; then
        # A missing pin can trigger a download even with an existing toolchains directory.
        compiler=$(RUSTUP_AUTO_INSTALL=0 rustup which --toolchain "$pinned" rustc 2>/dev/null) || compiler=
        builder=$(RUSTUP_AUTO_INSTALL=0 rustup which --toolchain "$pinned" cargo 2>/dev/null) || builder=
    fi
    rust=$(RUSTUP_HOME="$rust_home" RUSTUP_AUTO_INSTALL=0 "$compiler" --version 2>/dev/null | awk '{print $2}')
    cargo=$(RUSTUP_HOME="$rust_home" RUSTUP_AUTO_INSTALL=0 "$builder" --version 2>/dev/null | awk '{print $2}')
    version Rust "${rust:-missing} with Cargo ${cargo:-missing}" "$pinned with Cargo $pinned" failed
}

doctor_port() {
    if ! fields=$(/usr/sbin/lsof -nP -iTCP:"$1" -sTCP:LISTEN -Fp 2>&1); then
        if [ -z "$fields" ]; then
            report passed "Port $1" free
        else
            report 'not checked' "Port $1" 'listener lookup unavailable' 'Check lsof.'
        fi
        return
    fi
    holders=
    for pid in $(printf '%s\n' "$fields" | awk '/^p[0-9]+$/ {print substr($0,2)}'); do
        parent=$(ps -p "$pid" -o ppid= 2>/dev/null | awk '{print $1}')
        cmd=$(ps -p "$pid" -o comm= 2>/dev/null) || cmd=unknown
        folder=$(/usr/sbin/lsof -a -p "$pid" -d cwd -Fn 2>/dev/null | sed -n 's/^n//p')
        note="another program, parent ${parent:-unknown}"
        if [ "$parent" = 1 ]; then
            note='another program, parent gone'
            case "$folder/" in
                "$(pwd -P)/"*) note="parent gone, stop manually with kill -TERM $pid" ;;
            esac
        fi
        holders="$holders PID $pid $cmd in ${folder:-unknown} ($note)"
    done
    report warning "Port $1" "held$holders" "Review the holder of port $1."
}

doctor_settings() {
    read_settings
    case "$seen" in *" TICK_SECRET "*) echo present ;; esac
}

doctor() {
    compose_min=5.5.1
    sqlx_version=0.9.1
    dbmate_version=2.39.0
    pg_major=18
    result=0
    next=
    unset SETUP_DATABASE_URL MIGRATION_DATABASE_URL DATABASE_URL PRIVATE_LINK_KEY \
        POSTGRES_PASSWORD APP_PASSWORD MIGRATION_PASSWORD
    doctor_docker
    doctor_rust
    version 'SQLx CLI' "$(sqlx --version 2>/dev/null | awk '{print $2}')" "$sqlx_version" warning
    version Node "$(node -v 2>/dev/null | sed 's/^v//;s/\..*//')" "$node_major" failed
    presence npm
    for tool in psql pg_dump; do
        version "$tool" "$("$tool" -V 2>/dev/null | awk '{split($3,v,"."); print v[1]}')" "$pg_major" failed
    done
    version dbmate "$(dbmate --env-file /dev/null --version 2>/dev/null | awk '{print $3}')" "$dbmate_version" warning
    presence mkcert
    presence /usr/bin/openssl

    if [ ! -e .env ]; then
        report warning Settings 'no .env' 'make db-up'
    elif [ ! -f .env ]; then
        report failed Settings '.env is not a regular file' 'Check the .env path.'
    elif [ ! -r .env ]; then
        report failed Settings 'cannot read .env' 'Check .env read permissions.'
    elif ! settings=$(doctor_settings 2>&1); then
        report failed Settings "$settings" 'Correct .env as described in the README.'
    elif ! msg=$(check_private 2>&1); then
        report warning Settings "$msg" 'Check .env permissions and access controls.'
    elif [ -z "$settings" ]; then
        report warning Settings "no TICK_SECRET" "make db-up"
    else
        report passed Settings accepted
    fi
    if [ "$docker_ok" = no ]; then
        report 'not checked' Project 'Docker unavailable'
    elif msg=$(project_status 2>&1); then
        report passed Project "$msg"
    else
        case "$msg" in
            "Compose project "*) msg="$msg If moved, stop the old container, remove only the stopped container, keep its volume and run make db-up." ;;
            *) msg='Cannot query Docker.' ;;
        esac
        report failed Project "$msg" 'Check the Compose project and folder.'
    fi

    authority=$HOME/.config/logicshades/mkcert
    if [ ! -d "$authority" ] || [ ! -f "$authority/rootCA.pem" ]; then
        report failed Authority 'authority or public certificate missing' 'Follow the README authority setup.'
    elif [ -f "$authority/rootCA-key.pem" ]; then
        report passed Authority 'signing key present'
    else
        report passed Authority 'signing key away'
    fi
    for host in "$order" "$api"; do
        if msg=$(check_files "$tls_dir" "$host" 2>&1 && check_certificate "$tls_dir" "$host" 2>&1); then
            if [ -n "$msg" ]; then report warning "$host certificate" "$msg" 'make certs'
            else report passed "$host certificate" valid; fi
        else
            report failed "$host certificate" "$msg" 'make certs'
        fi
    done
    for host in "$order" "$api"; do
        if msg=$(check_names "$host" 2>&1); then
            report passed "$host" '127.0.0.1 only'
        else
            report failed "$host" "$msg" 'Check the hosts entries in the README.'
        fi
    done
    doctor_port 5173
    doctor_port 8080
    echo "Next: ${next:-nothing needed}"
    exit "$result"
}

if [ "$1" = doctor ]; then doctor; fi

if [ "$fresh" = yes ]; then
    umask 077
    need docker psql
    guard_project
    (set -C; cat > .env <<EOF
APP_ENV=local
PGPORT=$port
SETUP_DATABASE_URL=postgres://postgres:$(password)@127.0.0.1:$port/postgres?sslmode=disable
MIGRATION_DATABASE_URL=postgres://ls_migrate:$(password)@127.0.0.1:$port/logicshades_dev?sslmode=disable
DATABASE_URL=postgres://ls_app:$(password)@127.0.0.1:$port/logicshades_dev?sslmode=disable
EOF
    )
fi

read_settings
case "$1" in
    db-up) if [ "$fresh" = no ]; then need docker psql; fi ;;
    db-down) need docker ;;
    migrate) need dbmate ;;
    prepare|seed|run|dev|dev-backend) need cargo ;;
    check) need psql dbmate cargo ;;
    copy|drop|disable|enable) need psql ;;
esac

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
    case "$seen" in *" TICK_SECRET "*) export TICK_SECRET ;; esac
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
            [ "${#PRIVATE_LINK_KEY}" = 64 ] || settings_error 'Invalid PRIVATE_LINK_KEY'
            case "$seen" in *" TICK_SECRET "*) ;; *) check_private TICK_SECRET ;; esac ;;
        *) check_private PRIVATE_LINK_KEY ;;
    esac
    if [ "$fresh" = no ]; then guard_project; fi
    for key in PRIVATE_LINK_KEY TICK_SECRET; do
        case "$seen" in *" $key "*) continue ;; esac
        new_key=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
        [ "${#new_key}" = 64 ] || settings_error "Cannot generate $key"
        sep=''
        last=$(tail -c 1 .env) || settings_error 'Cannot check .env ending'
        if [ -n "$last" ]; then sep='
'; fi
        printf '%s%s=%s\n' "$sep" "$key" "$new_key" >> .env
    done
    compose up -d --wait
    APP_PASSWORD="$(secret "$DATABASE_URL")" MIGRATION_PASSWORD="$(secret "$MIGRATION_DATABASE_URL")" \
        admin -f dev/roles.sql 2>/dev/null || { echo 'Role setup failed' >&2; exit 1; }
    privileges logicshades_dev
    ;;
db-down) guard_project; compose stop ;;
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
