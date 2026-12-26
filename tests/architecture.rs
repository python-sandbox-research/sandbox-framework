use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn framework_compiles_without_worker_api_database_or_broker_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("framework-core-{}", std::process::id()));
    fs::create_dir_all(&temporary).unwrap();
    let source = root.join("src/lib.rs");
    fs::write(
        temporary.join("Cargo.toml"),
        format!(
            r#"
[workspace]
[package]
name = "boundary_check"
version = "0.0.0"
edition = "2024"
[lib]
path = {source:?}
[features]
python = []
serde = []
[dependencies]
uuid = "1"
"#
        ),
    )
    .unwrap();
    let output = Command::new(env!("CARGO"))
        .current_dir(&temporary)
        .args(["check", "--offline", "--target-dir", "target"])
        .output()
        .unwrap();
    fs::remove_dir_all(temporary).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
