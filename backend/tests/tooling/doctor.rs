use super::*;
use std::{collections::BTreeMap, os::unix::fs::PermissionsExt, path::Path};
#[allow(dead_code)]
#[path = "../support/tls.rs"]
mod tls;
use tls::{API, Certificates, ORDER};

// A rejected call must remain observable even when the caller ignores its exit status.
// Never record arguments: unexpected calls could contain credentials.
const DIAGNOSTICS: &str = r#"
if [ "${CHECK_DOCTOR:-}" = yes ]; then
    tls="$ROOT/.config/logicshades/dev-tls"
    case "${0##*/}" in
        rustc|cargo)
            if [ "${RUSTUP_AUTO_INSTALL:-}" != 0 ]; then
                touch "$ROOT/unprotected-version"
                exit 1
            fi ;;
    esac
    case "${0##*/}:$#:$*" in
        'cargo:1:--version'|'rustc:1:--version'|'sqlx:1:--version'|\
        'rustup:4:which --toolchain 1.100.0 rustc'|'rustup:4:which --toolchain 1.100.0 cargo'|\
        'dbmate:3:--env-file /dev/null --version'|'node:1:-v'|\
        'psql:1:-V'|'pg_dump:1:-V'|\
        'docker:4:context inspect --format {{.Endpoints.docker.Host}}'|\
        'docker:3:version --format {{.Server.Version}}'|\
        'docker:3:compose version --short'|\
        'docker:6:ps -a --filter label=com.docker.compose.project=test-project --format {{.Status}}|{{.Label "com.docker.compose.project.working_dir"}}'|\
        'dscacheutil:5:-q host -a name order.logicshades.test'|\
        'dscacheutil:5:-q host -a name api.logicshades.test'|\
        "openssl:5:x509 -in $tls/"*".pem -noout -text"|\
        "openssl:5:x509 -in $tls/"*".pem -noout -pubkey"|\
        "openssl:6:x509 -in $tls/"*".pem -noout -checkend 0"|\
        "openssl:6:x509 -in $tls/"*".pem -noout -checkend 2592000"|\
        "openssl:6:pkey -in $tls/"*"-key.pem -passin pass: -pubout"|\
        'lsof:4:-nP -iTCP:5173 -sTCP:LISTEN -Fp'|'lsof:4:-nP -iTCP:8080 -sTCP:LISTEN -Fp'|\
        'lsof:6:-a -p '*" -d cwd -Fn"|'ps:4:-p '*" -o ppid="|'ps:4:-p '*" -o comm=") ;;
        *) : > "$ROOT/unexpected-call"; exit 1 ;;
    esac
fi
"#;

fn stub(t: &Sandbox, name: &str, body: &str) {
    let path = t.0.join("bin").join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\nset -eu\n{DIAGNOSTICS}\n{body}\n"),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn fixture() -> Sandbox {
    fixture_in(&env::temp_dir())
}

fn fixture_in(parent: &Path) -> Sandbox {
    let t = Sandbox::new_in(parent);
    let file = t.0.join("dev/local.sh");
    let mut source = fs::read_to_string(&file).unwrap();
    for path in ["/usr/bin/dscacheutil", "/usr/sbin/lsof", "/usr/bin/openssl"] {
        let name = path.rsplit('/').next().unwrap();
        source = source.replace(path, &format!("$ROOT/bin/{name}"));
    }
    fs::write(file, source).unwrap();
    fs::write(t.0.join("rust-toolchain.toml"), "channel = \"1.100.0\"\n").unwrap();
    t.write(&format!(
        "{}PRIVATE_LINK_KEY={}\nTICK_SECRET={}\nLOG_LEVEL=sensitive\n",
        settings(PORT),
        "d".repeat(64),
        "e".repeat(64)
    ));
    fs::set_permissions(t.0.join(".env"), fs::Permissions::from_mode(0o600)).unwrap();
    for (tool, body) in [
        (
            "docker",
            r#"test -z "$(env | grep '^PG' || :)"
test -z "${PRIVATE_LINK_KEY+x}${TICK_SECRET+x}${DATABASE_URL+x}${SETUP_DATABASE_URL+x}${MIGRATION_DATABASE_URL+x}"
case "$1" in
context) echo unix:///test ;;
version) echo 29 ;;
compose) test "$2" = version; echo 5.5.1 ;;
ps) echo "Up (healthy)|${OWNER:-$ROOT/dev}" ;;
*) exit 5 ;;
esac"#,
        ),
        ("rustc", "echo rustc 1.100.0"),
        ("cargo", "echo cargo 1.100.0"),
        ("node", "echo v26.1.0"),
        ("npm", "exit 4"),
        ("sqlx", "echo sqlx-cli 0.9.1"),
        ("dbmate", "echo dbmate version 2.39.0"),
        ("psql", "echo 'psql (PostgreSQL) 18.7'"),
        ("pg_dump", "echo 'pg_dump (PostgreSQL) 18.7'"),
        ("mkcert", "touch \"$ROOT/ran-mkcert\"; exit 1"),
        ("openssl", "exec /usr/bin/openssl \"$@\""),
        ("dscacheutil", "echo 'ip_address: 127.0.0.1'"),
        ("lsof", "exit 1"),
    ] {
        stub(&t, tool, body);
    }
    let base = t.0.join(".config/logicshades");
    let authority = base.join("mkcert");
    fs::create_dir_all(&authority).unwrap();
    fs::write(authority.join("rootCA.pem"), "fixture").unwrap();
    let tls = base.join("dev-tls");
    fs::create_dir(&tls).unwrap();
    let certs = Certificates::new();
    for host in [API, ORDER] {
        fs::copy(certs.dir.join(host), tls.join(format!("{host}.pem"))).unwrap();
        fs::copy(
            certs.dir.join(format!("{host}.key")),
            tls.join(format!("{host}-key.pem")),
        )
        .unwrap();
    }
    t
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(snapshot(&path));
            files.insert(path, vec![]);
        } else {
            files.insert(path.clone(), fs::read(path).unwrap());
        }
    }
    files
}

fn exposes_port(text: &str, root: &Path, physical: &Path) -> bool {
    // lsof reports a physical path even when TMPDIR goes through a symlink.
    let text = text
        .replace(physical.to_str().unwrap(), "<sandbox>")
        .replace(root.to_str().unwrap(), "<sandbox>");
    text.lines().any(|line| {
        if line.starts_with("warning: Port ") {
            line.replace(&format!("PID {PORT} "), "PID <pid> ")
                .replace(&format!("parent {PORT})"), "parent <pid>)")
                .replace(&format!("kill -TERM {PORT})"), "kill -TERM <pid>)")
                .contains(PORT)
        } else {
            line.contains(PORT)
        }
    })
}

#[test]
fn settings_port_is_distinct_from_listener_metadata() {
    let root = Path::new("/tmp/sandbox-61234");
    let physical = Path::new("/private/fixture-61234/sandbox");
    for path in [root, physical] {
        let line = format!(
            "warning: Port 5173 - held PID {PORT} development in {}/backend (parent gone, stop manually with kill -TERM {PORT})",
            path.display()
        );
        assert!(!exposes_port(&line, root, physical));
        assert!(exposes_port(
            &format!("{line} PGPORT={PORT}"),
            root,
            physical
        ));
    }
    assert!(exposes_port(
        &format!("passed: Settings - {PORT}"),
        root,
        physical
    ));
}

fn doctor(t: &Sandbox, success: bool) -> String {
    let mut cmd = t.command("doctor");
    let before = snapshot(&t.0);
    let output = cmd
        .env("CHECK_DOCTOR", "yes")
        .env("RUSTUP_AUTO_INSTALL", "1")
        .env("PGHOSTADDR", "hidden")
        .env("PGPASSWORD", "hidden")
        .output()
        .unwrap();
    assert!(before == snapshot(&t.0), "doctor changed the sandbox");
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout).unwrap();
    for marker in [
        "sensitive",
        "hidden",
        &"a".repeat(48),
        &"b".repeat(48),
        &"c".repeat(48),
        &"d".repeat(64),
        &"e".repeat(64),
    ] {
        assert!(!text.contains(marker), "settings exposed");
    }
    let physical = t.0.canonicalize().unwrap();
    assert!(
        !exposes_port(&text, &t.0, &physical),
        "settings port exposed"
    );
    assert_eq!(output.status.success(), success);
    let labels = [
        "Docker",
        "Compose",
        "Rust",
        "SQLx CLI",
        "Node",
        "npm",
        "psql",
        "pg_dump",
        "dbmate",
        "mkcert",
        "$ROOT/bin/openssl",
        "Settings",
        "Project",
        "Authority",
        "order.logicshades.test certificate",
        "api.logicshades.test certificate",
        ORDER,
        API,
        "Port 5173",
        "Port 8080",
    ];
    assert_eq!(text.lines().count(), labels.len() + 1);
    for (line, label) in text.lines().zip(labels) {
        let (state, body) = line.split_once(": ").unwrap();
        assert!(matches!(
            state,
            "passed" | "warning" | "failed" | "not checked"
        ));
        assert!(
            body.starts_with(&format!(
                "{} - ",
                label.replace("$ROOT", t.0.to_str().unwrap())
            )),
            "{label}"
        );
    }
    assert!(text.lines().last().unwrap().starts_with("Next: "));
    text
}

#[test]
fn complete_read_only_report_and_first_setup() {
    let t = fixture();
    let good = doctor(&t, true);
    assert_eq!(good.matches("passed: ").count(), 20);
    assert!(good.ends_with("Next: nothing needed\n"));
    assert!(good.contains("Up (healthy)") && good.contains("signing key away"));
    fs::remove_file(t.0.join(".env")).unwrap();
    assert!(doctor(&t, true).ends_with("Next: make db-up\n"));
    t.write("UNKNOWN=sensitive\n");
    assert!(doctor(&t, false).contains("Line 1: unknown setting"));
    t.write(&settings(PORT));
    fs::set_permissions(t.0.join(".env"), fs::Permissions::from_mode(0o604)).unwrap();
    assert!(doctor(&t, true).contains("warning: Settings - Others can read .env"));
    fs::remove_dir_all(t.0.join(".config")).unwrap();
    let bad = doctor(&t, false);
    assert!(bad.contains("failed: Authority") && bad.matches("Missing certificate").count() == 2);
}

#[test]
fn unreadable_settings_produce_one_failure_and_preserve_permissions() {
    let t = fixture();
    let file = t.0.join(".env");
    let mut cmd = t.command("doctor");
    let before = snapshot(&t.0);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(
        fs::File::open(&file).unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied,
        "this test requires a non-root user"
    );

    let out = cmd.env("CHECK_DOCTOR", "yes").output().unwrap();
    let mode = fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    // Restore read access only after observing the doctor's effect on the mode.
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(mode, 0);
    assert!(before == snapshot(&t.0));
    assert!(!out.status.success() && out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 21);
    assert_eq!(
        text.lines().nth(11),
        Some("failed: Settings - cannot read .env")
    );
    assert_eq!(text.matches("passed: ").count(), 19);
    assert!(text.ends_with("passed: Port 8080 - free\nNext: Check .env read permissions.\n"));
}

#[test]
fn reports_missing_tools_individually_and_together() {
    let t = fixture();
    let tools = [
        ("docker", "Docker"),
        ("cargo", "Rust"),
        ("rustc", "Rust"),
        ("sqlx", "SQLx CLI"),
        ("node", "Node"),
        ("npm", "npm"),
        ("psql", "psql"),
        ("pg_dump", "pg_dump"),
        ("dbmate", "dbmate"),
        ("mkcert", "mkcert"),
        ("openssl", "/openssl"),
    ];
    for (tool, label) in tools {
        let path = t.0.join("bin").join(tool);
        let away = t.0.join("away");
        fs::rename(&path, &away).unwrap();
        let report = doctor(&t, false);
        assert!(
            report
                .lines()
                .any(|l| l.starts_with("failed: ") && l.contains(label)),
            "{label}"
        );
        fs::rename(away, path).unwrap();
    }
    for (tool, _) in tools {
        fs::remove_file(t.0.join("bin").join(tool)).unwrap();
    }
    let report = doctor(&t, false);
    assert!(report.contains("not checked: Compose") && report.contains("not checked: Project"));
    assert!(report.contains("passed: Port 8080") && report.matches("failed: ").count() >= 10);
}

#[test]
fn versions_project_and_resolver_are_checked() {
    let t = fixture();
    stub(&t, "sqlx", "echo sqlx-cli 0.8.0");
    stub(&t, "dbmate", "echo dbmate version 2.38.0");
    let docker = fs::read_to_string(t.0.join("bin/docker")).unwrap();
    fs::write(t.0.join("bin/docker"), docker.replace("5.5.1", "5.4.9")).unwrap();
    let text = doctor(&t, true);
    for part in [
        "5.4.9 below lowest verified 5.5.1",
        "found 0.8.0, expected 0.9.1",
        "found 2.38.0, expected 2.39.0",
    ] {
        assert!(text.contains(part));
    }
    stub(&t, "node", "echo v25.0.0");
    stub(&t, "psql", "echo 'psql (PostgreSQL) 17.1'");
    stub(&t, "pg_dump", "echo 'pg_dump (PostgreSQL) 16.2'");
    stub(
        &t,
        "dscacheutil",
        "echo 'ip_address: 127.0.0.1'; echo 'ipv6_address: ::1'",
    );
    fs::write(
        t.0.join("bin/docker"),
        docker.replace("$ROOT/dev", "/elsewhere/dev"),
    )
    .unwrap();
    let text = doctor(&t, false);
    for part in [
        "found 25, expected 26",
        "found 17, expected 18",
        "found 16, expected 18",
        "Set the hosts entry",
        "/elsewhere/dev",
        "keep its volume",
    ] {
        assert!(text.contains(part));
    }
}

#[test]
fn reports_orphans_without_signalling_them() {
    let t = fixture();
    let mut child = Command::new("sleep").arg("60").spawn().unwrap();
    let pid = child.id();
    stub(
        &t,
        "lsof",
        &format!(
            r#"case "$*" in *cwd*) printf 'n%s/backend\n' "$(pwd -P)" ;; *5173*) echo p{pid} ;; *) exit 1 ;; esac"#
        ),
    );
    stub(
        &t,
        "ps",
        "case \"$*\" in *ppid*) echo 1 ;; *) echo development ;; esac",
    );
    let result = std::panic::catch_unwind(|| {
        let text = doctor(&t, true);
        assert!(
            text.contains(&format!("PID {pid} development"))
                && text.contains(&format!("kill -TERM {pid}"))
        );
        stub(
            &t,
            "ps",
            "case \"$*\" in *ppid*) echo 2 ;; *) echo development ;; esac",
        );
        assert!(!doctor(&t, true).contains("kill -TERM"));
        stub(&t, "ps", "echo 1");
        stub(
            &t,
            "lsof",
            &format!("case \"$*\" in *cwd*) echo n/elsewhere ;; *) echo p{pid} ;; esac"),
        );
        assert!(!doctor(&t, true).contains("kill -TERM"));
    });
    let alive = child.try_wait().unwrap().is_none();
    if alive {
        let _ = child.kill();
    }
    child.wait().unwrap();
    assert!(alive);
    if let Err(error) = result {
        std::panic::resume_unwind(error);
    }
}

#[test]
fn shell_and_doctor_reject_bad_certificates_before_launch() {
    for (case, message) in [
        ("missing", "Missing certificate for"),
        ("key", "Missing key for"),
        ("mode", "Protect the key for"),
        ("name", "Certificate must name only"),
        ("expired", "Expired certificate for"),
        ("mismatch", "Invalid or mismatched key for"),
    ] {
        let t = fixture();
        let dir = t.0.join(".config/logicshades/dev-tls");
        let pem = dir.join(format!("{API}.pem"));
        let key = dir.join(format!("{API}-key.pem"));
        match case {
            "missing" => fs::remove_file(pem).unwrap(),
            "key" => fs::remove_file(key).unwrap(),
            "mode" => fs::set_permissions(key, fs::Permissions::from_mode(0o640)).unwrap(),
            "name" => {
                fs::copy(dir.join(format!("{ORDER}.pem")), pem).unwrap();
            }
            "expired" => {
                let mut cert = rcgen::CertificateParams::new(vec![API.to_owned()]).unwrap();
                cert.not_after = rcgen::date_time_ymd(2001, 1, 1);
                fs::write(
                    pem,
                    cert.self_signed(&rcgen::KeyPair::generate().unwrap())
                        .unwrap()
                        .pem(),
                )
                .unwrap();
            }
            _ => {
                fs::copy(dir.join(format!("{ORDER}-key.pem")), key).unwrap();
            }
        }
        stub(
            &t,
            "cargo",
            r#"if [ "$1" = --version ]; then echo cargo 1.100.0; else touch "$ROOT/started"; fi"#,
        );
        let out = t.command("dev-backend").output().unwrap();
        let expected = format!("{message} {API}");
        assert!(
            !out.status.success() && String::from_utf8_lossy(&out.stderr).starts_with(&expected),
            "{case}"
        );
        assert!(!t.0.join("started").exists());
        assert!(doctor(&t, false).contains(&expected));
    }
}

#[test]
fn interrupted_renewal_names_the_preserved_backup() {
    let t = fixture();
    let base = t.0.join(".config/logicshades");
    fs::write(base.join("mkcert/rootCA-key.pem"), "fixture").unwrap();
    stub(&t, "mkcert", "test \"$1\" = -CAROOT && echo \"$CAROOT\"");
    fs::create_dir(base.join("dev-tls.renew")).unwrap();
    fs::rename(base.join("dev-tls"), base.join("dev-tls.renew/old")).unwrap();
    let before = snapshot(&base);
    let out = t.command("certs").output().unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("~/.config/logicshades/dev-tls.renew/old")
    );
    assert!(snapshot(&base) == before);
}

#[test]
fn doctor_skips_linked_rust_proxies_without_a_toolchain_directory() {
    let t = fixture();
    stub(&t, "cargo", r#"touch "$ROOT/proxy-ran"; exit 1"#);
    fs::remove_file(t.0.join("bin/rustc")).unwrap();
    fs::hard_link(t.0.join("bin/cargo"), t.0.join("bin/rustc")).unwrap();

    assert!(doctor(&t, false).contains("failed: Rust - missing toolchain 1.100.0"));
    fs::create_dir(t.0.join(".rustup")).unwrap();
    assert!(doctor(&t, false).contains("failed: Rust - missing toolchain 1.100.0"));
}

#[test]
fn doctor_keeps_a_lone_proxy_from_creating_a_rust_home() {
    let t = fixture();
    stub(
        &t,
        "cargo",
        r#"mkdir -p "${RUSTUP_HOME:-$HOME/.rustup}" 2>/dev/null || exit 1"#,
    );
    assert!(doctor(&t, false).contains("failed: Rust - found 1.100.0 with Cargo missing"));
}

#[test]
fn doctor_disables_auto_install_for_both_rustup_lookups() {
    let t = fixture();
    let toolchains = t.0.join(".rustup/toolchains");
    fs::create_dir_all(&toolchains).unwrap();
    stub(
        &t,
        "rustup",
        r#"
# Make an unprotected lookup observable even if doctor suppresses the error.
if [ "$RUSTUP_AUTO_INSTALL" != 0 ]; then
    mkdir "$HOME/.rustup/update-hashes"
    exit 1
fi
test -d "$HOME/.rustup/toolchains/$3" || exit 1
echo "$ROOT/bin/$4"
"#,
    );
    let missing = doctor(&t, false);
    assert!(missing.contains("failed: Rust - found missing with Cargo missing"));
    assert!(missing.ends_with("Next: Install Rust 1.100.0 with Cargo 1.100.0.\n"));

    fs::create_dir(toolchains.join("1.100.0")).unwrap();
    assert!(doctor(&t, true).contains("passed: Rust - 1.100.0 with Cargo 1.100.0"));
}

#[test]
fn doctor_checks_docker_prerequisites_and_never_bootstraps_rust() {
    let t = fixture();
    stub(&t, "rustup", "touch \"$ROOT/unexpected-bootstrap\"");
    assert!(doctor(&t, false).contains("missing toolchain 1.100.0"));
    fs::remove_file(t.0.join("bin/rustup")).unwrap();

    for (endpoint, failure, expected) in [
        ("tcp://remote.invalid", "", "local socket required"),
        ("unix:///test", "version", "daemon unavailable"),
        ("unix:///test", "compose", "Compose missing"),
    ] {
        stub(
            &t,
            "docker",
            &format!(
                r#"
case "$1" in
    context) echo {endpoint} ;;
    {failure}) exit 1 ;;
    version) echo 29 ;;
    *) touch "$ROOT/unexpected-query" ;;
esac"#,
                failure = if failure.is_empty() {
                    "unused"
                } else {
                    failure
                }
            ),
        );
        let text = doctor(&t, false);
        assert!(text.contains(expected));
        assert!(text.contains("not checked: Compose") && text.contains("not checked: Project"));
    }
}

#[test]
fn non_regular_settings_are_rejected_without_waiting_for_a_writer() {
    use std::{
        os::unix::process::CommandExt,
        process::Stdio,
        time::{Duration, Instant},
    };

    let t = fixture();
    let file = t.0.join(".env");
    fs::remove_file(&file).unwrap();
    for fifo in [false, true] {
        if fifo {
            assert!(
                Command::new("mkfifo")
                    .arg(&file)
                    .status()
                    .unwrap()
                    .success()
            );
        } else {
            fs::create_dir(&file).unwrap();
        }
        for action in ["db-up", "doctor"] {
            let mut cmd = t.command(action);
            if action == "doctor" {
                cmd.env("CHECK_DOCTOR", "yes");
            }
            let mut child = cmd
                .process_group(0)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while child.try_wait().unwrap().is_none() {
                if Instant::now() >= deadline {
                    // Include the command substitution blocked opening the FIFO.
                    let _ = Command::new("/bin/kill")
                        .arg("-KILL")
                        .arg(format!("-{}", child.id()))
                        .status();
                    let _ = child.kill();
                    child.wait().unwrap();
                    panic!("{action} blocked on non-regular settings");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let out = child.wait_with_output().unwrap();
            assert!(!out.status.success());
            if action == "doctor" {
                let text = String::from_utf8(out.stdout).unwrap();
                assert!(text.contains("failed: Settings - .env is not a regular file"));
                assert!(text.contains("passed: Port 8080"));
                assert!(text.ends_with("Next: Check the .env path.\n"));
                assert!(out.stderr.is_empty() && !t.0.join("unexpected-call").exists());
            } else {
                assert!(out.stdout.is_empty());
                assert!(
                    out.stderr
                        == b"Local PostgreSQL is not running or not reachable. Run make db-up.\n"
                );
            }
        }
        if !fifo {
            fs::remove_dir(&file).unwrap();
        }
    }
}

#[test]
fn missing_tick_warning_is_read_only() {
    let t = fixture();
    t.write(&format!(
        "{}PRIVATE_LINK_KEY={}\n",
        settings(PORT),
        "a".repeat(64)
    ));
    let text = doctor(&t, true);
    assert!(text.contains("warning: Settings - no TICK_SECRET\n"));
    assert!(text.ends_with("Next: make db-up\n"));
}

#[test]
fn only_the_serving_backend_receives_the_tick_setting() {
    let parent = Sandbox::new();
    for action in ["run", "dev-backend", "dev"] {
        let t = fixture_in(&parent.0);
        // Keep both dev children alive until each has checked its environment.
        fs::write(
            t.0.join("wait-for-peer"),
            r#"i=0
while [ ! -f "$1" ] && [ "$i" -lt 40 ]; do
    sleep 0.05
    i=$((i + 1))
done"#,
        )
        .unwrap();
        stub(
            &t,
            "cargo",
            r#"test "$*" = 'run --locked --example development'
test "$TICK_SECRET" = "$(printf '%064d' 0 | tr 0 e)"
touch "$ROOT/backend-ok"
if [ "$ACTION" = dev ]; then sh "$ROOT/wait-for-peer" "$ROOT/vite-ok"; fi"#,
        );
        stub(
            &t,
            "npm",
            r#"test -z "${TICK_SECRET+x}"
touch "$ROOT/npm-ok""#,
        );
        stub(
            &t,
            "node",
            r#"test -z "${TICK_SECRET+x}"
if [ "$1" = -e ]; then exit 0; fi
test "$1" = node_modules/vite/bin/vite.js
# Vite receives only PATH and the sandbox HOME.
ROOT=$HOME
touch "$ROOT/vite-ok"
sh "$ROOT/wait-for-peer" "$ROOT/backend-ok""#,
        );
        let out = t
            .command(action)
            .env("ACTION", action)
            .env("TICK_SECRET", "inherited")
            .output()
            .unwrap();
        assert!(!parent.0.join("vite-ok").exists(), "{action}");
        assert!(t.0.join("backend-ok").exists(), "{action}");
        if action != "dev-backend" {
            assert!(t.0.join("npm-ok").exists());
        }
        if action == "dev" {
            assert!(t.0.join("vite-ok").exists());
        } else {
            assert!(!t.0.join("vite-ok").exists());
            assert!(out.status.success());
        }
    }
}
