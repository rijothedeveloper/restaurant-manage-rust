use std::{
    env, fs,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::PathBuf,
    process::{Command, Output},
};
use uuid::Uuid;

const PORT: &str = "61234";
const NAMES: &[&str] = &[
    "APP_ENV",
    "SESSION_IDLE_SECONDS",
    "SESSION_MAX_SECONDS",
    "SESSION_RATE_LIMIT_REQUESTS",
    "SESSION_RATE_LIMIT_WINDOW_MS",
    "REQUEST_BODY_MAX_BYTES",
    "CART_MAX_LINES",
    "CART_LINE_MAX_QUANTITY",
    "CONFIRMATION_ADDRESS_LIMIT",
    "CONFIRMATION_NUMBER_LIMIT",
    "CONFIRMATION_LIMIT_WINDOW_MS",
    "CONFIRMATION_RESPONSE_BUDGET_MS",
    "PRIVATE_LINK_KEY",
    "TICK_SECRET",
    "PGPORT",
    "SETUP_DATABASE_URL",
    "MIGRATION_DATABASE_URL",
    "DATABASE_URL",
    "PORT",
    "DB_POOL_MAX",
    "DB_ACQUIRE_TIMEOUT_MS",
    "HEALTH_TIMEOUT_MS",
    "LOG_LEVEL",
    "PUBLIC_RATE_LIMIT_REQUESTS",
    "PUBLIC_RATE_LIMIT_WINDOW_MS",
    "RATE_LIMIT_MAX_ADDRESSES",
    "FRONTEND_DIR",
    "CORS_ALLOWED_ORIGINS",
];
const HOSTILE: &[&str] = &[
    "PGHOSTADDR",
    "PGHOST",
    "PGSERVICE",
    "PGSERVICEFILE",
    "PGSYSCONFDIR",
    "PGDATABASE",
    "PGUSER",
    "PGPASSFILE",
    "PGPASSWORD",
    "PGOPTIONS",
    "PGSSLMODE",
    "PGTARGETSESSIONATTRS",
    "PGLOADBALANCEHOSTS",
    "PSQLRC",
    "PG_FUTURE_OPTION",
];

fn settings(port: &str) -> String {
    let mut s = format!("APP_ENV=local\nPGPORT={port}\n");
    for (key, role, db, digit) in [
        ("SETUP_DATABASE_URL", "postgres", "postgres", "a"),
        (
            "MIGRATION_DATABASE_URL",
            "ls_migrate",
            "logicshades_dev",
            "b",
        ),
        ("DATABASE_URL", "ls_app", "logicshades_dev", "c"),
    ] {
        s.push_str(&format!(
            "{key}=postgres://{role}:{}@127.0.0.1:{port}/{db}?sslmode=disable\n",
            digit.repeat(48)
        ));
    }
    s
}

// Record only checked invocations. Never write credentials to the transcript.
const STUB: &str = r#"#!/bin/sh
set -eu
test -z "${TICK_SECRET+x}"
tool=${0##*/}
if [ "$tool" = node ] && [ "$1" = -e ]; then exit 0; fi
echo "$tool" >> "$ROOT/calls"
pg=$(env | sed -n 's/^\(PG[^=]*\)=.*/\1/p')
test -z "${PSQLRC+x}"
if [ "$tool" = docker ]; then
    case "$1" in
        ps|version|context) query=yes ;;
        compose) if [ "$2" = version ]; then query=yes; fi ;;
    esac
    if [ "${query:-}" = yes ]; then
        test -z "$pg"
        test -z "${SETUP_DATABASE_URL+x}${MIGRATION_DATABASE_URL+x}${DATABASE_URL+x}${PRIVATE_LINK_KEY+x}"
        test -z "${POSTGRES_PASSWORD+x}${APP_PASSWORD+x}${MIGRATION_PASSWORD+x}"
        case "$1" in
            ps)
                test "$2" = -a
                test "$4" = "label=com.docker.compose.project=$COMPOSE_PROJECT_NAME"
                if [ -n "${QUERY_ERROR:-}" ]; then echo 'daemon unavailable' >&2; exit 1; fi
                if [ -n "${OWNER:-}" ]; then echo "Up (healthy)|$OWNER"; fi ;;
            version) echo 29 ;;
            context) echo unix:///test ;;
            compose) echo 5.5.1 ;;
        esac
        exit 0
    fi
fi
while IFS='=' read -r key value; do
    case "$key" in
        PGPORT) port=$value ;;
        SETUP_DATABASE_URL) setup=$value ;;
        MIGRATION_DATABASE_URL) migration=$value ;;
        DATABASE_URL) app=$value ;;
    esac
done < "$ROOT/.env"
password=${setup#*://*:}
password=${password%%@*}
if printf '%s\n' "$@" | grep -Eq '[0-9a-f]{48}|postgres://'; then exit 1; fi
case "$tool" in
    docker)
        test "$APP_ENV" = local
        test "$pg" = PGPORT
        test "$PGPORT" = "$port"
        test "$COMPOSE_DISABLE_ENV_FILE" = 1
        test "$COMPOSE_PROJECT_NAME" = test-project
        test "$POSTGRES_PASSWORD" = "$password"
        test "$SETUP_DATABASE_URL" = "$setup"
        test "$MIGRATION_DATABASE_URL" = "$migration"
        test "$DATABASE_URL" = "$app" ;;
    psql)
        test "$pg" = PGPASSWORD
        test "$PGPASSWORD" = "$password"
        case "$* " in "-h 127.0.0.1 -p $port -U postgres -d postgres -Xqw -v ON_ERROR_STOP=1 "*) ;; *) exit 1;; esac ;;
    *) test -z "$pg" ;;
esac
case "$tool $*" in
    "dbmate "*)
        test "$1" = --env-file && test "$2" = /dev/null || exit 1
        case "$*" in
            *--no-dump-schema*)
                test "$MIGRATION_DATABASE_URL" = "${migration%/*}/logicshades_template?sslmode=disable"
                test "$DATABASE_URL" = "${app%/*}/logicshades_template?sslmode=disable" ;;
            *" dump")
                test "$MIGRATION_DATABASE_URL" = "${migration%/*}/logicshades_template?sslmode=disable"
                test "$DATABASE_URL" = "${app%/*}/logicshades_template?sslmode=disable"
                : > "$6" ;;
            *) test "$MIGRATION_DATABASE_URL" = "$migration"
               test "$DATABASE_URL" = "$app" ;;
        esac ;;
    "cargo sqlx "*) test "$3" = --no-dotenv ;;
    "cargo test "*) test -z "${SETUP_DATABASE_URL+x}" ;;
    "cargo run "*) test "$MIGRATION_DATABASE_URL" = "$migration" ;;
esac
if [ "$tool" != psql ]; then echo "$tool $*" >> "$ROOT/calls"; fi
if [ "$tool" = docker ] && [ -n "${EXPECT_PORT+x}" ]; then
    test "$PORT" = "$EXPECT_PORT"
    test "${LOG_LEVEL-unset}" = ""
fi
"#;

struct Sandbox(PathBuf);
impl Drop for Sandbox {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0)
            && !std::thread::panicking()
        {
            panic!("sandbox cleanup failed: {error}");
        }
    }
}
impl Sandbox {
    fn new() -> Self {
        Self::new_in(&env::temp_dir())
    }
    fn new_in(parent: &std::path::Path) -> Self {
        let root = parent.join(Uuid::now_v7().to_string());
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let sandbox = Self(root);
        let root = &sandbox.0;
        for dir in ["dev", "backend", "frontend", "db", "db/migrations", "bin"] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        for file in ["db/migrations/1.sql", "db/schema.sql"] {
            fs::write(root.join(file), "").unwrap();
        }
        for tool in ["docker", "psql", "dbmate", "cargo", "node", "npm"] {
            let file = root.join("bin").join(tool);
            fs::write(&file, STUB).unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let original = fs::read_to_string("../dev/local.sh").unwrap();
        let fixed = "/opt/homebrew/opt/postgresql@18/bin";
        let bin = root.join("bin");
        let bin = bin.to_str().unwrap();
        assert_eq!(original.matches(fixed).count(), 2);
        let copy = original.replace(fixed, bin);
        assert_eq!(copy.replace(bin, fixed), original);
        fs::write(root.join("dev/local.sh"), copy).unwrap();
        sandbox
    }
    fn write(&self, s: &str) {
        fs::write(self.0.join(".env"), s).unwrap();
    }
    fn command(&self, action: &str) -> Command {
        fs::write(self.0.join("calls"), "").unwrap();
        let mut cmd = Command::new("/bin/sh");
        cmd.current_dir(&self.0)
            .args(["dev/local.sh", action])
            .env_clear()
            .env("ROOT", &self.0)
            .env("HOME", &self.0)
            .env("TMPDIR", &self.0)
            .env("PATH", format!("{}/bin:/usr/bin:/bin", self.0.display()))
            .env("COMPOSE_PROJECT_NAME", "test-project");
        cmd
    }
    fn calls(&self) -> String {
        fs::read_to_string(self.0.join("calls")).unwrap()
    }
    fn run(&self, cmd: &mut Command) -> String {
        let before = fs::read(self.0.join(".env")).ok();
        let result = cmd.output().unwrap();
        assert!(result.status.success(), "unexpected refusal");
        if let Some(bytes) = before {
            assert!(fs::read(self.0.join(".env")).unwrap() == bytes);
        }
        assert!(!self.0.join("marker").exists());
        self.calls()
    }
    fn refused(&self, result: Output, reason: &str) {
        assert!(!result.status.success());
        assert!(self.calls().is_empty());
        assert!(result.stdout.is_empty());
        assert!(
            result.stderr == format!("{reason}. See README, Local database settings.\n").as_bytes()
        );
        assert!(!self.0.join("marker").exists());
    }
    fn reject(&self, action: &str, s: &str, reason: &str) {
        self.write(s);
        let out = self
            .command(action)
            .env("PGPORT", PORT)
            .env("DATABASE_URL", "caller")
            .env("SETUP_DATABASE_URL", "caller")
            .env("MIGRATION_DATABASE_URL", "caller")
            .output()
            .unwrap();
        self.refused(out, reason);
        assert!(fs::read_to_string(self.0.join(".env")).unwrap() == s);
    }
}

#[test]
fn filters_inherited_settings_and_pins_tool_inputs() {
    let t = Sandbox::new();
    t.write(&settings(PORT));
    let invalid = t
        .command("migrate")
        .env("PG-invalid", "hidden")
        .output()
        .unwrap();
    t.refused(invalid, "Cannot clear inherited PG variables");
    for names in HOSTILE.iter().map(std::slice::from_ref).chain([HOSTILE]) {
        for (action, expected) in [
            (
                "migrate",
                "dbmate --env-file /dev/null -e MIGRATION_DATABASE_URL",
            ),
            (
                "prepare",
                "cargo sqlx prepare --no-dotenv -- --all-targets --locked",
            ),
            ("seed", "cargo run --locked --example seed"),
            ("check", "cargo test --locked"),
            ("db-down", "docker compose -f dev/compose.yaml stop"),
        ] {
            let mut cmd = t.command(action);
            for name in names {
                cmd.env(name, "hostile");
            }
            let calls = t.run(cmd.env("PGPORT", "1"));
            assert!(calls.contains(expected));
            if action == "check" {
                assert!(calls.contains("psql\n"));
                assert!(
                    calls.contains(
                        "cargo sqlx prepare --no-dotenv --check -- --all-targets --locked"
                    )
                );
                assert_eq!(calls.matches("dbmate --env-file /dev/null").count(), 2);
                assert!(calls.contains("--no-dump-schema") && calls.contains(" dump\n"));
            }
        }
    }
}

#[test]
fn first_run_and_existing_ports() {
    for port in [None, Some(""), Some(PORT), Some("1"), Some("65535")] {
        let t = Sandbox::new();
        let mut cmd = t.command("db-up");
        if let Some(p) = port {
            cmd.env("PGPORT", p);
        }
        let calls = t.run(&mut cmd);
        assert!(calls.contains("docker compose -f dev/compose.yaml up -d --wait"));
        assert!(calls.contains("psql\n"));
        let s = fs::read_to_string(t.0.join(".env")).unwrap();
        let p = port.filter(|x| !x.is_empty()).unwrap_or("5432");
        assert!(s.contains(&format!("PGPORT={p}\n")));
        assert_eq!(s.matches(&format!("@127.0.0.1:{p}/")).count(), 3);
        t.run(t.command("db-up").env("PGPORT", "65536"));
    }
    let t = Sandbox::new();
    for port in [
        "0",
        "05432",
        "65536",
        "543210",
        "5432,db.example.net:6432",
        "x",
    ] {
        let out = t.command("db-up").env("PGPORT", port).output().unwrap();
        t.refused(out, "Invalid PGPORT");
        assert!(!t.0.join(".env").exists());
    }
}

#[test]
fn rejects_invalid_file_ports_before_launch() {
    let t = Sandbox::new();
    for port in [
        "",
        "0",
        "05432",
        "65536",
        "543210",
        "5432,db.example.net:6432",
    ] {
        t.reject("db-up", &settings(port), "Invalid PGPORT");
    }
}

#[test]
fn exact_addresses_on_every_path() {
    let t = Sandbox::new();
    let good = settings(PORT);
    for line in good.lines().skip(2) {
        let (key, url) = line.split_once('=').unwrap();
        let (role_pass, rest) = url
            .strip_prefix("postgres://")
            .unwrap()
            .split_once('@')
            .unwrap();
        let (role, pass) = role_pass.split_once(':').unwrap();
        let db = rest.split_once('/').unwrap().1.split_once('?').unwrap().0;
        let mut bad = vec![
            url.replace(PORT, "61235"),
            url.replace(&format!(":{PORT}"), ""),
            url.replacen(&format!("//{role}:"), "//other:", 1),
            url.replace(&format!("/{db}?"), "/other?"),
            url.replacen("postgres://", "postgresql://", 1),
            url.replace("?sslmode=disable", ""),
            url.replace("disable", "require"),
            format!("{url}x"),
        ];
        for host in [
            "db.invalid",
            "localhost",
            "127.0.0.2",
            "[::1]",
            "127.0.0.1:61234,127.0.0.2",
        ] {
            bad.push(url.replace("127.0.0.1", host));
        }
        for value in [
            "",
            "short",
            &"a".repeat(49),
            &"F".repeat(48),
            &"@".repeat(48),
            &"g".repeat(48),
        ] {
            bad.push(url.replace(pass, value));
        }
        for parameter in ["hostaddr", "host", "port", "service", "options", "user"] {
            bad.push(format!("{url}&{parameter}=other"));
        }
        for address in &bad {
            t.reject(
                "migrate",
                &good.replace(url, address),
                &format!("Invalid {key}"),
            );
        }
        for action in [
            "db-up",
            "db-down",
            "prepare",
            "seed",
            "check",
            "run",
            "dev",
            "dev-backend",
            "copy",
            "drop",
            "enable",
            "disable",
        ] {
            t.reject(
                action,
                &good.replace(url, &bad[0]),
                &format!("Invalid {key}"),
            );
        }
    }
}

#[test]
fn literal_settings_and_known_names() {
    let t = Sandbox::new();
    let mut s = settings(PORT);
    s.push_str(&format!("\n#comment\nTICK_SECRET={}\n", "f".repeat(64)));
    for name in NAMES {
        if !s
            .lines()
            .any(|line| line.split_once('=').is_some_and(|(key, _)| key == *name))
        {
            s.push_str(&format!("{name}=\n"));
        }
    }
    s = s.replace("\nPORT=\n", "\n");
    s.push_str("PORT=1;>marker");
    t.write(&s);
    t.run(t.command("db-down").env("EXPECT_PORT", "1;>marker"));
    for name in [
        "PATH",
        "HOME",
        "PGHOSTADDR",
        "PGSERVICE",
        "PGHOST",
        "COMPOSE_PROJECT_NAME",
        "COMPOSE_DISABLE_ENV_FILE",
        "DOCKER_HOST",
        "RUSTC_WRAPPER",
        "CARGO_HOME",
        "TLS_KEY_FILE",
        "DYLD_INSERT_LIBRARIES",
        "port",
        "UNKNOWN",
    ] {
        t.reject(
            "check",
            &format!("{}{name}=hidden", settings(PORT)),
            "Line 6: unknown setting, check the list",
        );
    }
}

#[test]
fn malformed_duplicate_and_missing_lines() {
    let t = Sandbox::new();
    let s = settings(PORT);
    for (line, reason) in [
        ("bad", "expected NAME=value"),
        ("PGPORT=1", "duplicate PGPORT"),
        ("PORT=1; touch marker", "space, tab or carriage return"),
        ("PORT=\t", "space, tab or carriage return"),
        ("PORT=1\r", "space, tab or carriage return"),
    ] {
        t.reject(
            "db-up",
            &format!("{s}{line}\n"),
            &format!("Line 6: {reason}"),
        );
    }
    for value in [
        "$(>marker)",
        "`>marker`",
        "'quoted'",
        "\"quoted\"",
        "$",
        "\\",
    ] {
        t.reject(
            "check",
            &format!("{s}PORT={value}\n"),
            "Line 6: forbidden character in PORT",
        );
    }
    for line in s.lines().skip(1) {
        let key = line.split_once('=').unwrap().0;
        t.reject("db-up", &s.replace(line, ""), &format!("Missing {key}"));
    }
}

#[test]
fn only_test_database_names_reach_administration() {
    let t = Sandbox::new();
    t.write(&settings(PORT));
    let id = "a".repeat(32);
    for action in ["copy", "disable", "enable", "drop"] {
        for db in [
            "postgres",
            "logicshades_dev",
            "logicshades_template",
            &format!("ls_test_{}", id.to_uppercase()),
            &format!("ls_test_{}", &id[1..]),
            &format!("ls_test_{id}0"),
            &format!("ls_test_{id};"),
        ] {
            assert!(!t.command(action).arg(db).output().unwrap().status.success());
            assert!(t.calls().is_empty());
        }
        assert!(
            t.run(t.command(action).arg(format!("ls_test_{id}")))
                .contains("psql")
        );
    }
}

#[test]
fn gate_environment_is_clean() {
    assert!(!env::vars_os().any(|(name, _)| name.to_string_lossy().starts_with("PG")));
    assert!(env::var_os("SETUP_DATABASE_URL").is_none());
    assert!(env::var_os("PSQLRC").is_none());
}

#[test]
fn hostile_caller_cannot_redirect_test_database() {
    let name = format!("ls_test_{}", Uuid::now_v7().simple());
    let control = |action: &str| {
        Command::new("/bin/sh")
            .args(["../dev/local.sh", action, &name])
            .env("PGHOSTADDR", "127.0.0.2")
            .env("PGSERVICE", "missing_m26_service")
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(control("copy"));
    let disabled = control("disable");
    let enabled = control("enable");
    assert!(control("drop"));
    assert!(disabled && enabled);
}

#[path = "tooling/link_key.rs"]
mod link_key;

#[path = "tooling/doctor.rs"]
mod doctor;
#[path = "tooling/reliability.rs"]
mod reliability;
