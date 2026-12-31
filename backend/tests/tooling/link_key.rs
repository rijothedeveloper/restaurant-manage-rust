use super::*;

#[test]
fn frontend_install_does_not_receive_link_key() {
    let t = Sandbox::new();
    t.write(&format!(
        "{}PRIVATE_LINK_KEY={}\nTICK_SECRET={}\n",
        settings(PORT),
        "e".repeat(64),
        "a".repeat(64)
    ));

    // Bypass only the disposable copy's TLS prerequisites. Stop at npm before
    // either server starts, and record only whether the variable was present.
    let script = t.0.join("dev/local.sh");
    let source = fs::read_to_string(&script).unwrap();
    fs::write(
        script,
        source.replace("check_hosts() {", "check_hosts() { return 0;"),
    )
    .unwrap();
    fs::write(
        t.0.join("bin/npm"),
        r#"#!/bin/sh
test "$1" = ci || exit 2
if [ -n "${PRIVATE_LINK_KEY+x}${TICK_SECRET+x}" ]; then echo present; else echo absent; fi
exit 42
"#,
    )
    .unwrap();
    for action in ["dev", "dev-frontend"] {
        let mut cmd = t.command(action);
        if action == "dev-frontend" {
            cmd.env("PRIVATE_LINK_KEY", "b".repeat(64));
        }
        let result = cmd.output().unwrap();
        assert_eq!(result.status.code(), Some(42));
        assert_eq!(
            String::from_utf8(result.stdout).unwrap().trim(),
            "absent",
            "{action}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn readable_acl_blocks_key_append_even_with_mode_600() {
    let t = Sandbox::new();
    let path = t.0.join(".env");
    let original = settings(PORT);
    t.write(&original);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let acl = || {
        Command::new("/bin/ls")
            .arg("-ldne")
            .arg(&path)
            .output()
            .unwrap()
            .stdout
    };
    assert!(
        Command::new("/bin/chmod")
            .args(["+a", "everyone allow read"])
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    let before = acl();
    assert!(String::from_utf8_lossy(&before).contains("allow read"));
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let result = t.command("db-up").output().unwrap();
    assert!(
        fs::read(&path).unwrap() == original.as_bytes(),
        "key appended despite read ACL"
    );
    assert!(acl() == before);
    t.refused(
        result,
        "Others can read .env. Protect it before adding PRIVATE_LINK_KEY",
    );

    // A deny-only ACL grants no read access. Keep it while appending once.
    assert!(
        Command::new("/bin/chmod")
            .args(["-N"])
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new("/bin/chmod")
            .args(["+a", "everyone deny writeattr"])
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    assert!(t.command("db-up").status().unwrap().success());
    let file = fs::read_to_string(&path).unwrap();
    assert!(file.starts_with(&original) && file.matches("PRIVATE_LINK_KEY=").count() == 1);
    assert!(String::from_utf8_lossy(&acl()).contains("deny writeattr"));
    t.run(&mut t.command("db-up"));
}
