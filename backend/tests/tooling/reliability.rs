use super::*;
use std::os::unix::fs::PermissionsExt;

fn check_key(t: &Sandbox, prefix: Option<&str>) {
    let file = t.0.join(".env");
    let text = fs::read_to_string(&file).unwrap();
    let (before, key) = text.split_once("PRIVATE_LINK_KEY=").unwrap();
    if let Some(original) = prefix {
        assert!(before == format!("{}\n", original.trim_end_matches('\n')));
    }
    assert!(before.ends_with('\n'));
    let (key, secret) = key.split_once("TICK_SECRET=").unwrap();
    let secret = secret.strip_suffix('\n').unwrap();
    assert!(secret.len() == 64 && secret.bytes().all(|c| b"0123456789abcdef".contains(&c)));
    let key = key.strip_suffix('\n').unwrap();
    assert!(key.len() == 64 && key.bytes().all(|c| b"0123456789abcdef".contains(&c)));
    t.run(&mut t.command("db-up"));
    assert!(fs::read_to_string(file).unwrap() == text);
}

#[test]
fn fresh_file_and_key_append_are_private_and_idempotent() {
    let t = Sandbox::new();
    t.run(&mut t.command("db-up"));
    let path = t.0.join(".env");
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    check_key(&t, None);
    let data = settings(PORT);
    for old in [data.as_str(), data.trim_end()] {
        t.write(old);
        assert!(t.command("db-up").output().unwrap().status.success());
        check_key(&t, Some(old));
    }
}

#[test]
fn unsafe_files_and_invalid_keys_stop_before_docker() {
    let t = Sandbox::new();
    let path = t.0.join(".env");
    let data = settings(PORT);
    for mode in [0o640, 0o604, 0o600] {
        t.write(&data);
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        if mode != 0o600 {
            t.reject(
                "db-up",
                &data,
                "Others can read .env. Protect it before adding PRIVATE_LINK_KEY",
            );
        }
    }
    for key in ["a".repeat(63), "g".repeat(64), "A".repeat(64)] {
        t.reject(
            "db-up",
            &format!("{data}PRIVATE_LINK_KEY={key}\n"),
            "Invalid PRIVATE_LINK_KEY",
        );
    }
    let pair = format!("PRIVATE_LINK_KEY={}\n", "a".repeat(64)).repeat(2);
    t.reject(
        "db-up",
        &format!("{data}{pair}"),
        "Line 7: duplicate PRIVATE_LINK_KEY",
    );
}

#[test]
fn ownership_precedes_writes_and_compose_mutations() {
    for action in ["db-up", "db-down"] {
        for existing in [false, true] {
            if !existing && action == "db-down" {
                continue;
            }
            let t = Sandbox::new();
            let path = t.0.join(".env");
            let old = settings(PORT);
            if existing {
                t.write(&old);
                fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
            }
            for error in [false, true] {
                let mut cmd = t.command(action);
                if error {
                    cmd.env("QUERY_ERROR", "yes");
                } else {
                    cmd.env("OWNER", "/another copy/dev");
                }
                let out = cmd
                    .env("PGHOST", "untrusted")
                    .env("PRIVATE_LINK_KEY", "hidden")
                    .env("PGPASSWORD", "hidden")
                    .output()
                    .unwrap();
                assert!(!out.status.success() && out.stdout.is_empty());
                let msg = String::from_utf8(out.stderr).unwrap();
                if error {
                    assert_eq!(msg, "daemon unavailable\n");
                } else {
                    for part in [
                        "test-project",
                        "/another copy/dev",
                        "COMPOSE_PROJECT_NAME",
                        "PGPORT",
                    ] {
                        assert!(msg.contains(part));
                    }
                }
                assert_eq!(t.calls(), "docker\n");
                if existing {
                    assert!(fs::read_to_string(&path).unwrap() == old);
                } else {
                    assert!(!path.exists());
                }
            }
            let alias = t.0.join("alias");
            std::os::unix::fs::symlink(t.0.join("dev"), &alias).unwrap();
            let out = t.command(action).env("OWNER", alias).output().unwrap();
            assert!(out.status.success());
            assert!(t.calls().contains("docker compose -f dev/compose.yaml"));
        }
    }
}

#[test]
fn missing_tools_precede_mutations_and_real_role_errors_survive() {
    for (action, tool) in [
        ("db-up", "docker"),
        ("db-up", "psql"),
        ("db-down", "docker"),
        ("migrate", "dbmate"),
        ("prepare", "cargo"),
        ("seed", "cargo"),
        ("dev-backend", "cargo"),
        ("dev", "cargo"),
        ("run", "cargo"),
        ("check", "cargo"),
        ("check", "dbmate"),
        ("check", "psql"),
        ("copy", "psql"),
        ("disable", "psql"),
        ("enable", "psql"),
        ("drop", "psql"),
    ] {
        let t = Sandbox::new();
        if action != "db-up" {
            t.write(&settings(PORT));
        }
        fs::remove_file(t.0.join("bin").join(tool)).unwrap();
        let out = t.command(action).output().unwrap();
        assert!(!out.status.success() && out.stdout.is_empty(), "{action}");
        assert!(
            out.stderr == format!("Missing {tool}. Run make doctor.\n").as_bytes(),
            "{action} {tool}"
        );
        assert!(t.calls().is_empty());
        if action == "db-up" {
            assert!(!t.0.join(".env").exists());
        }
    }
    let t = Sandbox::new();
    fs::write(t.0.join("bin/psql"), "#!/bin/sh\nexit 8\n").unwrap();
    let out = t.command("db-up").output().unwrap();
    assert!(!out.status.success() && out.stderr == b"Role setup failed\n");
}

#[test]
fn tools_receive_only_the_addresses_they_need() {
    let t = Sandbox::new();
    t.write(&format!(
        "{}PRIVATE_LINK_KEY={}\nTICK_SECRET={}\n",
        settings(PORT),
        "e".repeat(64),
        "b".repeat(64)
    ));
    fs::write(
        t.0.join("bin/cargo"),
        r#"#!/bin/sh
set -eu
test -z "${SETUP_DATABASE_URL+x}"
test -z "${TICK_SECRET+x}"
case "$1" in
 sqlx) test -z "${MIGRATION_DATABASE_URL+x}" && test -n "$DATABASE_URL" || exit 2 ;;
 run) test -z "${DATABASE_URL+x}" && test -n "$MIGRATION_DATABASE_URL" || exit 2 ;;
esac
echo "$1" >> "$ROOT/calls"
"#,
    )
    .unwrap();
    for (cmd, sub) in [("prepare", "sqlx"), ("seed", "run")] {
        assert!(t.run(&mut t.command(cmd)).contains(sub));
    }
    fs::write(t.0.join("bin/cargo"), STUB).unwrap();
    let script = t.0.join("dev/local.sh");
    fs::write(
        &script,
        fs::read_to_string(&script)
            .unwrap()
            .replace("check_hosts() {", "check_hosts() { return 0;"),
    )
    .unwrap();
    fs::write(t.0.join("bin/npm"),r#"#!/bin/sh
test -z "${SETUP_DATABASE_URL+x}${MIGRATION_DATABASE_URL+x}${DATABASE_URL+x}${PRIVATE_LINK_KEY+x}${TICK_SECRET+x}" || exit 3
echo "$1" >> "$ROOT/calls"
if [ "$1" = run ] && [ "$2" = build ]; then exit 42; fi
"#).unwrap();
    for action in ["check", "run"] {
        let out = t.command(action).output().unwrap();
        assert_eq!(out.status.code(), Some(42));
        assert!(t.calls().contains("ci\n"));
    }
}

#[test]
fn empty_project_name_uses_compose_name_and_checks_all_owners() {
    let t = Sandbox::new();
    fs::write(t.0.join("dev/compose.yaml"), "name: sandbox-local\n").unwrap();
    fs::write(
        t.0.join("bin/docker"),
        r#"#!/bin/sh
set -eu
test "$1" = ps
test "$4" = label=com.docker.compose.project=sandbox-local
echo "Exited|$ROOT/dev"
echo "Exited|/other/dev"
echo "Up|$ROOT/dev"
"#,
    )
    .unwrap();
    for name in [None, Some("")] {
        let mut cmd = t.command("db-up");
        cmd.env_remove("COMPOSE_PROJECT_NAME");
        if let Some(value) = name {
            cmd.env("COMPOSE_PROJECT_NAME", value);
        }
        let out = cmd.output().unwrap();
        assert!(!out.status.success());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("sandbox-local belongs to /other/dev")
        );
        assert!(!t.0.join(".env").exists());
    }
}

#[test]
fn tick_append_preserves_every_byte_and_refuses_unsafe_settings() {
    let t = Sandbox::new();
    let path = t.0.join(".env");
    let original = format!(
        "{}PRIVATE_LINK_KEY={}\n#kept",
        settings(PORT),
        "a".repeat(64)
    );
    for ending in ["", "\n"] {
        let data = format!("{original}{ending}");
        t.write(&data);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o604)).unwrap();
        t.refused(
            t.command("db-up").output().unwrap(),
            "Others can read .env. Protect it before adding TICK_SECRET",
        );
        assert!(fs::read_to_string(&path).unwrap() == data);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(t.command("db-up").output().unwrap().status.success());
        let text = fs::read_to_string(&path).unwrap();
        let secret = text
            .strip_prefix(&format!("{original}\nTICK_SECRET="))
            .unwrap()
            .strip_suffix('\n')
            .unwrap();
        assert!(secret.len() == 64 && secret.bytes().all(|c| b"0123456789abcdef".contains(&c)));
        t.run(&mut t.command("db-up"));
    }
    for value in [
        String::new(),
        "a".repeat(63),
        "A".repeat(64),
        "g".repeat(64),
        "0".repeat(65),
    ] {
        t.reject(
            "db-up",
            &format!("{original}\nTICK_SECRET={value}\n"),
            "Invalid TICK_SECRET",
        );
    }
    t.write(&format!("{original}\nTICK_SECRET={}\n", "f".repeat(64)));
    for action in ["check", "db-down", "seed", "prepare", "migrate", "db-up"] {
        t.run(t.command(action).env("TICK_SECRET", "inherited"));
    }
    let db = format!("ls_test_{}", Uuid::now_v7().simple());
    for action in ["copy", "disable", "enable", "drop"] {
        let calls = t.run(t.command(action).arg(&db).env("TICK_SECRET", "inherited"));
        assert!(calls.contains("psql\n"), "{action}");
    }
}

#[test]
fn tick_cannot_escape_through_exported_scratch_variables() {
    for (alias, fresh) in [("value", false), ("new_key", true)] {
        let t = Sandbox::new();
        if !fresh {
            t.write(&format!(
                "{}PRIVATE_LINK_KEY={}\nTICK_SECRET={}\n",
                settings(PORT),
                "a".repeat(64),
                "e".repeat(64)
            ));
        }
        // Check the entire environment before the stand-in parses any settings.
        // Compare in memory, including for a freshly generated secret.
        fs::write(
            t.0.join("bin/docker"),
            r#"#!/bin/sh
set -eu
if [ "$1" = ps ] && [ ! -f "$ROOT/.env" ]; then exit 0; fi
awk -F= '
    $1 == "TICK_SECRET" && length($2) == 64 {
        found = 1
        for (key in ENVIRON) if (index(ENVIRON[key], $2)) { print "leaked"; exit 42 }
    }
    END { if (!found) exit 43 }
' "$ROOT/.env" >> "$ROOT/calls"
echo checked >> "$ROOT/calls"
"#,
        )
        .unwrap();
        let action = if fresh { "db-up" } else { "db-down" };
        let result = t.command(action).env(alias, "inherited").output().unwrap();
        assert!(
            !t.calls().contains("leaked"),
            "secret in child environment via {alias}"
        );
        assert!(
            result.status.success(),
            "{alias} status {:?}",
            result.status.code()
        );
        assert!(t.calls().contains("checked"));
    }
}

#[test]
fn inherited_settings_scratch_names_are_all_unexported() {
    let t = Sandbox::new();
    t.write(&format!(
        "{}PRIVATE_LINK_KEY={}\nTICK_SECRET={}\n",
        settings(PORT),
        "a".repeat(64),
        "e".repeat(64)
    ));
    fs::write(
        t.0.join("bin/docker"),
        r#"#!/bin/sh
test -z "${line+x}${value+x}${new_key+x}${TICK_SECRET+x}" || exit 42
echo checked >> "$ROOT/calls"
"#,
    )
    .unwrap();
    let mut cmd = t.command("db-down");
    for key in ["line", "value", "new_key", "TICK_SECRET"] {
        cmd.env(key, "inherited");
    }
    assert!(cmd.output().unwrap().status.success());
    assert!(t.calls().contains("checked"));
}
