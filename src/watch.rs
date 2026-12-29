use crate::manifest::{self, MANIFESTS, Manifest};
use crate::process::Signals;
use crate::report::Output;
use crate::runner::{self, Tools};
use crate::{Error, Result};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

#[path = "watch_match.rs"]
mod matcher;

fn compile_patterns(patterns: &[String], signals: &Signals) -> Result<Vec<regex::Regex>> {
    manifest::validate_watch_ignore(patterns)?;
    patterns
        .iter()
        .map(|pattern| {
            signals.check()?;
            matcher::compile(pattern)
        })
        .collect()
}

const IGNORED: &[&str] = &[
    ".git",
    ".direnv",
    ".devenv",
    ".cargo-tmp",
    ".ruff_cache",
    ".pytest_cache",
    "__pycache__",
    "target",
    "node_modules",
    "vendor",
    "result",
    "obsidian",
    "law-main",
];
#[derive(Debug, PartialEq, Eq)]
pub struct Stamp {
    modified: SystemTime,
    changed: (i64, i64),
    size: u64,
    inode: u64,
    device: u64,
}
pub type Snapshot = BTreeMap<PathBuf, Stamp>;

fn logical_path(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn snapshot(root: &Path, patterns: &[String], signals: &Signals) -> Result<Snapshot> {
    snapshot_filtered(root, &compile_patterns(patterns, signals)?, signals)
}

fn snapshot_filtered(
    root: &Path,
    patterns: &[regex::Regex],
    signals: &Signals,
) -> Result<Snapshot> {
    let ignored = |path: &Path| {
        let path = logical_path(path);
        patterns.iter().any(|pattern| pattern.is_match(&path))
    };
    let mut result = BTreeMap::new();
    let mut directories = vec![(root.to_path_buf(), 0_usize, false)];
    let mut seen = 0;
    while let Some((directory, depth, config_only)) = directories.pop() {
        signals.check()?;
        if depth > 256 {
            return Err(Error::new("watch directory depth exceeds 256"));
        }
        for entry in fs::read_dir(directory)? {
            signals.check()?;
            seen += 1;
            if seen > 200_000 {
                return Err(Error::new(
                    "watch tree exceeds 200000 entries; use watch_ignore",
                ));
            }
            let entry = entry?;
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .map_err(|_| Error::new("watch path escapes root"))?;
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            if metadata.is_dir() {
                if MANIFESTS
                    .iter()
                    .any(|name| Path::new(name).starts_with(relative))
                {
                    let config_only = config_only || ignored(relative);
                    directories.push((path, depth + 1, config_only));
                } else if !config_only
                    && !IGNORED.iter().any(|name| entry.file_name() == *name)
                    && !ignored(relative)
                {
                    directories.push((path, depth + 1, false));
                }
            } else if (MANIFESTS.iter().any(|name| relative == Path::new(name))
                || (!config_only && !ignored(relative)))
                && metadata.is_file()
            {
                result.insert(
                    relative.to_path_buf(),
                    Stamp {
                        modified: metadata.modified()?,
                        changed: (metadata.ctime(), metadata.ctime_nsec()),
                        size: metadata.len(),
                        inode: metadata.ino(),
                        device: metadata.dev(),
                    },
                );
            }
        }
    }
    Ok(result)
}

/// Switch to the new filter without consuming a concurrent manifest edit.
fn rebase_snapshot(
    root: &Path,
    previous: &mut Snapshot,
    filters: &[regex::Regex],
    signals: &Signals,
) -> Result<()> {
    let mut snapshot = snapshot_filtered(root, filters, signals)?;
    for manifest in MANIFESTS.map(Path::new) {
        snapshot.remove(manifest);
        if let Some((path, stamp)) = previous.remove_entry(manifest) {
            snapshot.insert(path, stamp);
        }
    }
    *previous = snapshot;
    Ok(())
}

pub fn watch(root: &Path, output: Output, tools: &Tools, signals: &Signals) -> Result<()> {
    // Stamp the manifest before reading it: a repair that follows the first
    // blocked report must still count as a change.
    let mut previous = snapshot(root, &["*".into()], signals)?;
    let mut document = match manifest::load(root) {
        Ok(document) => document,
        Err(error) => {
            crate::cli::report_blocked(&error, output);
            Manifest::empty()
        }
    };
    let mut filters = compile_patterns(&document.watch_ignore, signals)?;
    rebase_snapshot(root, &mut previous, &filters, signals)?;
    if document.version != 0 {
        runner::run(root, &document, "fast", output, tools, signals, None)?;
    }
    let mut changed_at = None;
    loop {
        signals.check()?;
        std::thread::sleep(Duration::from_millis(200));
        let current = match snapshot_filtered(root, &filters, signals) {
            Ok(snapshot) => snapshot,
            Err(error) if error.interrupted.is_some() => return Err(error),
            Err(error) => {
                crate::cli::report_blocked(&error, output);
                continue;
            }
        };
        if current != previous {
            previous = current;
            changed_at = Some(Instant::now());
        }
        if changed_at.is_none_or(|time| time.elapsed() < Duration::from_millis(500)) {
            continue;
        }
        let (loaded, compiled) = match manifest::load(root).and_then(|loaded| {
            compile_patterns(&loaded.watch_ignore, signals).map(|filters| (loaded, filters))
        }) {
            Ok(result) => result,
            Err(error) if error.interrupted.is_some() => return Err(error),
            Err(error) => {
                changed_at = None;
                crate::cli::report_blocked(&error, output);
                continue;
            }
        };
        if loaded.watch_ignore != document.watch_ignore
            && let Err(error) = rebase_snapshot(root, &mut previous, &compiled, signals)
        {
            if error.interrupted.is_some() {
                return Err(error);
            }
            crate::cli::report_blocked(&error, output);
            changed_at = Some(Instant::now());
            continue;
        }
        document = loaded;
        filters = compiled;
        changed_at = None;
        runner::run(root, &document, "fast", output, tools, signals, None)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_generated_files_but_not_manifest_and_tracks_restored_mtime_edits() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(".husky/checks")).unwrap();
        fs::write(root.path().join(manifest::HUSKY_MANIFEST), "initial").unwrap();
        fs::create_dir(root.path().join("target")).unwrap();
        fs::write(root.path().join("target/generated"), "a").unwrap();
        let before = snapshot(root.path(), &["*".into()], &Signals::none()).unwrap();
        fs::write(root.path().join("target/generated"), "b").unwrap();
        assert_eq!(
            before,
            snapshot(root.path(), &["*".into()], &Signals::none()).unwrap()
        );
        let metadata = fs::metadata(root.path().join(manifest::HUSKY_MANIFEST)).unwrap();
        std::thread::sleep(Duration::from_millis(2));
        fs::write(root.path().join(manifest::HUSKY_MANIFEST), "changed").unwrap();
        let file = fs::File::options()
            .write(true)
            .open(root.path().join(manifest::HUSKY_MANIFEST))
            .unwrap();
        file.set_times(fs::FileTimes::new().set_modified(metadata.modified().unwrap()))
            .unwrap();
        assert_ne!(
            before,
            snapshot(root.path(), &["*".into()], &Signals::none()).unwrap()
        );
    }
    #[test]
    fn ignore_globs_keep_fnmatch_unclosed_bracket_semantics() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("generated["), "fixture").unwrap();
        assert!(
            snapshot(root.path(), &["*[".into()], &Signals::none())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn logical_slashes_match_nested_ignore_patterns() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("generated")).unwrap();
        fs::write(root.path().join("generated/output.txt"), "fixture").unwrap();
        fs::write(root.path().join("source.txt"), "source").unwrap();
        let state = snapshot(root.path(), &["generated/*".into()], &Signals::none()).unwrap();
        assert_eq!(state.keys().collect::<Vec<_>>(), [Path::new("source.txt")]);
        assert_eq!(
            logical_path(&Path::new("nested").join("file.txt")),
            "nested/file.txt"
        );
    }
}
