use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn framework_compiles_without_worker_api_database_or_broker_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("framework-core-{}", std::process::id()));
    fs::create_dir_all(&temporary).unwrap();
    let output = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=framework_core",
        ])
        .arg(root.join("src/lib.rs"))
        .arg("--out-dir")
        .arg(&temporary)
        .output()
        .unwrap();
    fs::remove_dir_all(temporary).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
