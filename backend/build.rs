use std::{env, fs, io, path::Path};

fn main() -> io::Result<()> {
    let dir = Path::new("../db/migrations");
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut versions = Vec::new();
    if dir.try_exists()? {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "sql") {
                let (version, _) = path
                    .file_stem()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .split_once('_')
                    .expect("expected version_description.sql");
                assert!(
                    !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit()),
                    "invalid migration version"
                );
                versions.push(version.to_owned());
            }
        }
    }
    versions.sort();
    fs::write(
        Path::new(&env::var_os("OUT_DIR").unwrap()).join("versions.rs"),
        format!("&{versions:?}"),
    )
}
