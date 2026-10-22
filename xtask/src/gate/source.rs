use blake3::Hasher;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct SourceSnapshot {
    pub head: String,
    pub compared_to: String,
    pub fingerprint: String,
    pub content_fingerprint: String,
    pub changed_paths: Vec<String>,
}

pub fn workspace_root() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("xtask manifest has no workspace parent")?;
    fs::canonicalize(root).map_err(|error| format!("cannot resolve workspace root: {error}"))
}

pub fn snapshot(root: &Path, explicit_paths: &[String], base: Option<&str>) -> Result<SourceSnapshot, String> {
    let head = git_text(root, [OsStr::new("rev-parse"), OsStr::new("HEAD")])?;
    let comparison = base.unwrap_or("HEAD");
    validate_revision(comparison)?;
    let revision = format!("{comparison}^{{commit}}");
    let compare = git_text(root, [OsStr::new("rev-parse"), OsStr::new("--verify"), OsStr::new("--quiet"), OsStr::new("--end-of-options"), OsStr::new(&revision)])?;
    let manifest = super::catalog::Manifest::load(root)?;
    let source_paths = manifest.gates.iter()
        .filter(|gate| gate.tier != super::catalog::Tier::Manual)
        .flat_map(|gate| gate.paths.iter().cloned())
        .collect::<BTreeSet<_>>();
    let mut changed = paths_from_git(root, &compare)?;
    changed.extend(ignored_catalogue_paths(root, &source_paths)?);
    changed.extend(content_paths_outside_git(root)?);
    for path in explicit_paths {
        validate_repo_path(path)?;
        changed.insert(path.clone());
    }

    let content_files = regular_files(root, Path::new("content"))?;
    let content_fingerprint = digest_files(root, &content_files)?;
    let mut hasher = Hasher::new();
    add_field(&mut hasher, b"a2-source-snapshot-v1");
    add_field(&mut hasher, head.as_bytes());
    add_field(&mut hasher, compare.as_bytes());
    for input in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rust-toolchain", ".cargo/config.toml", ".cargo/config", "verification/gates.json"] {
        hash_path(root, &mut hasher, input)?;
    }
    add_field(&mut hasher, content_fingerprint.as_bytes());
    for path in &changed {
        hash_path(root, &mut hasher, path)?;
    }
    Ok(SourceSnapshot {
        head,
        compared_to: compare,
        fingerprint: hasher.finalize().to_hex().to_string(),
        content_fingerprint,
        changed_paths: changed.into_iter().collect(),
    })
}

pub fn validate_repo_path(value: &str) -> Result<(), String> {
    let path = Path::new(value);
    if value.is_empty() || path.is_absolute() || value.contains('\\') {
        return Err(format!("path must be a nonempty repository-relative path: {value:?}"));
    }
    if path.components().any(|part| !matches!(part, Component::Normal(_))) {
        return Err(format!("path contains a non-normal component: {value:?}"));
    }
    Ok(())
}

pub fn file_digest(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut hasher = Hasher::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|error| format!("{}: {error}", path.display()))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

fn validate_revision(value: &str) -> Result<(), String> {
    if value.is_empty() || value.starts_with('-') || value.chars().any(char::is_whitespace) {
        return Err("--base requires one revision name without leading dashes or whitespace".into());
    }
    Ok(())
}

fn paths_from_git(root: &Path, compare: &str) -> Result<BTreeSet<String>, String> {
    let mut result = BTreeSet::new();
    let diff = git_bytes(root, [OsStr::new("diff"), OsStr::new("--name-only"), OsStr::new("--no-renames"), OsStr::new("-z"), OsStr::new(compare), OsStr::new("--")])?;
    extend_nul_paths(&mut result, &diff)?;
    let untracked = git_bytes(root, [OsStr::new("ls-files"), OsStr::new("--others"), OsStr::new("--exclude-standard"), OsStr::new("-z")])?;
    extend_nul_paths(&mut result, &untracked)?;
    Ok(result)
}

fn ignored_catalogue_paths(root: &Path, catalogue_paths: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let mut command = Command::new("git");
    command.args(["ls-files", "--others", "--ignored", "--exclude-standard", "-z", "--"]);
    for path in catalogue_paths {
        let literal = format!(":(literal){}", path.trim_end_matches('/'));
        command.arg(literal);
    }
    command.current_dir(root).stdin(Stdio::null()).stderr(Stdio::piped()).stdout(Stdio::piped());
    let output = command.output().map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!("git {:?} failed: {}", command, String::from_utf8_lossy(&output.stderr).trim()));
    }
    let mut paths = BTreeSet::new();
    extend_nul_paths(&mut paths, &output.stdout)?;
    Ok(paths)
}

fn content_paths_outside_git(root: &Path) -> Result<BTreeSet<String>, String> {
    let tracked = git_bytes(root, [OsStr::new("ls-tree"), OsStr::new("-r"), OsStr::new("--name-only"), OsStr::new("-z"), OsStr::new("HEAD"), OsStr::new("--"), OsStr::new("content")])?;
    let mut known = BTreeSet::new();
    extend_nul_paths(&mut known, &tracked)?;
    let untracked = git_bytes(root, [OsStr::new("ls-files"), OsStr::new("--others"), OsStr::new("--exclude-standard"), OsStr::new("-z"), OsStr::new("--"), OsStr::new("content")])?;
    extend_nul_paths(&mut known, &untracked)?;
    Ok(regular_files(root, Path::new("content"))?.into_iter().filter(|path| !known.contains(path)).collect())
}

fn regular_files(root: &Path, relative: &Path) -> Result<Vec<String>, String> {
    let directory = root.join(relative);
    let metadata = match fs::symlink_metadata(&directory) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", directory.display())),
    };
    if metadata.file_type().is_symlink() {
        return Err(format!("source tree contains a symlink: {}", directory.display()));
    }
    if !metadata.is_dir() {
        return Err(format!("source tree is not a directory: {}", directory.display()));
    }
    let mut stack = vec![directory];
    let mut files = Vec::new();
    while let Some(directory) = stack.pop() {
        let mut entries = fs::read_dir(&directory).map_err(|error| format!("{}: {error}", directory.display()))?
            .collect::<Result<Vec<_>, _>>().map_err(|error| format!("{}: {error}", directory.display()))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            if metadata.file_type().is_symlink() {
                return Err(format!("source tree contains a symlink: {}", path.display()));
            }
            if metadata.is_dir() {
                stack.push(path);
            } else if metadata.is_file() {
                let relative = path.strip_prefix(root).map_err(|_| "content path escaped workspace root")?;
                let relative = relative.to_str().ok_or("non-UTF-8 content path is unsupported")?;
                files.push(relative.to_owned());
            } else {
                return Err(format!("source tree contains a non-regular file: {}", path.display()));
            }
        }
    }
    files.sort();
    Ok(files)
}

fn digest_files(root: &Path, paths: &[String]) -> Result<String, String> {
    let mut hasher = Hasher::new();
    add_field(&mut hasher, b"a2-content-source-v1");
    for path in paths {
        hash_path(root, &mut hasher, path)?;
    }
    Ok(hasher.finalize().to_hex().to_string())
}

fn hash_path(root: &Path, hasher: &mut Hasher, relative: &str) -> Result<(), String> {
    validate_repo_path(relative)?;
    let path = root.join(relative);
    let mut ancestor = root.to_path_buf();
    let components = Path::new(relative).components().collect::<Vec<_>>();
    for (index, component) in components.iter().enumerate() {
        ancestor.push(component.as_os_str());
        match fs::symlink_metadata(&ancestor) {
            Ok(metadata) if metadata.file_type().is_symlink() => return Err(format!("source path contains a symlink: {}", ancestor.display())),
            Ok(metadata) if index + 1 == components.len() && metadata.is_file() => break,
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) if index + 1 == components.len() => return Err(format!("source path is not a regular file: {}", ancestor.display())),
            Ok(_) => return Err(format!("source path has a non-directory parent: {}", ancestor.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                add_field(hasher, relative.as_bytes());
                add_field(hasher, b"missing");
                return Ok(());
            }
            Err(error) => return Err(format!("{}: {error}", ancestor.display())),
        }
    }
    let mut file = File::open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    add_field(hasher, relative.as_bytes());
    add_field(hasher, b"file");
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|error| format!("{}: {error}", path.display()))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    add_field(hasher, b"end-file");
    Ok(())
}

fn add_field(hasher: &mut Hasher, value: &[u8]) {
    hasher.update(&(value.len() as u64).to_le_bytes());
    hasher.update(value);
}

fn extend_nul_paths(paths: &mut BTreeSet<String>, output: &[u8]) -> Result<(), String> {
    for bytes in output.split(|byte| *byte == 0).filter(|bytes| !bytes.is_empty()) {
        let value = std::str::from_utf8(bytes).map_err(|_| "git reported a non-UTF-8 path; automatic path selection refuses it")?;
        validate_repo_path(value)?;
        paths.insert(value.to_owned());
    }
    Ok(())
}

fn git_text<'a, const N: usize>(root: &Path, args: [&'a OsStr; N]) -> Result<String, String> {
    let output = git_bytes(root, args)?;
    String::from_utf8(output).map(|value| value.trim().to_owned()).map_err(|_| "git returned non-UTF-8 metadata".into())
}

fn git_bytes<'a, const N: usize>(root: &Path, args: [&'a OsStr; N]) -> Result<Vec<u8>, String> {
    let mut command = Command::new("git");
    command.args(args).current_dir(root).stdin(Stdio::null()).stderr(Stdio::piped()).stdout(Stdio::piped());
    let output = command.output().map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!("git {:?} failed: {}", command, String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn source_paths_reject_symlinks_and_traversal() {
        let workspace = workspace_root().unwrap();
        let scratch = workspace.join(".work/tmp");
        fs::create_dir_all(&scratch).unwrap();
        let root = scratch.join(format!("gate-source-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("real"), b"source").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("real", root.join("alias")).unwrap();
        assert!(validate_repo_path("../outside").is_err());
        #[cfg(unix)]
        {
            let mut hasher = Hasher::new();
            assert!(hash_path(&root, &mut hasher, "alias").unwrap_err().contains("symlink"));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn git_path_records_keep_newlines_inside_a_single_path() {
        let mut paths = BTreeSet::new();
        extend_nul_paths(&mut paths, b"docs/line\nbreak.md\0src/lib.rs\0").unwrap();
        assert!(paths.contains("docs/line\nbreak.md"));
        assert!(paths.contains("src/lib.rs"));
        assert_eq!(paths.len(), 2);
    }

    #[test]
    fn ignored_inputs_under_catalogued_paths_are_discovered() {
        let workspace = workspace_root().unwrap();
        let scratch = workspace.join(".work/tmp");
        fs::create_dir_all(&scratch).unwrap();
        let root = scratch.join(format!("gate-source-ignored-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(root.join("testdata")).unwrap();
        fs::write(root.join(".gitignore"), "testdata/ignored.json\n").unwrap();
        fs::write(root.join("testdata/ignored.json"), b"fixture").unwrap();
        let output = Command::new("git").args(["init", "--quiet"]).current_dir(&root).output().unwrap();
        assert!(output.status.success());

        let paths = ignored_catalogue_paths(&root, &BTreeSet::from(["testdata/".into()])).unwrap();
        assert_eq!(paths, BTreeSet::from(["testdata/ignored.json".into()]));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_snapshot_stays_identical_when_rechecked_against_its_resolved_base() {
        let root = workspace_root().unwrap();
        let before = snapshot(&root, &[], None).unwrap();
        let after = snapshot(&root, &before.changed_paths, Some(&before.compared_to)).unwrap();
        assert_eq!(before, after);
    }
}
