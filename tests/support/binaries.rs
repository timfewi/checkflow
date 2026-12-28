use std::fs;
use std::path::{Path, PathBuf};

/// Cargo passes absolute program paths, Bazel paths relative to its runfiles.
pub fn resolve(program: &str) -> PathBuf {
    // Windows canonical paths use the verbatim prefix, which not every program accepts.
    if cfg!(windows) {
        return PathBuf::from(program);
    }
    fs::canonicalize(program).unwrap_or_else(|error| panic!("{program}: {error}"))
}

/// Copy through a child on Unix: a write descriptor in this process would leak
/// into parallel forks and make the first start of the copy fail with ETXTBSY.
#[allow(dead_code)]
pub fn install(program: &str, target: &Path) {
    let source = resolve(program);
    if fs::hard_link(&source, target).is_ok() {
        return;
    }
    #[cfg(unix)]
    assert!(
        std::process::Command::new("cp")
            .args([&source, target])
            .status()
            .unwrap()
            .success()
    );
    #[cfg(not(unix))]
    fs::copy(source, target).unwrap();
}
