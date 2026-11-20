use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAX_WAIT: Duration = Duration::from_secs(15);
const RETRY_INTERVAL: Duration = Duration::from_millis(100);

pub struct ResourceLease {
    _file: File,
    pub path: String,
    pub waited_millis: u64,
}

impl ResourceLease {
    pub fn acquire(root: &Path, requested_wait: Duration) -> Result<Self, String> {
        let common = shared_repository_root(root)?;
        let directory = common.join(".work/gates");
        ensure_directory(&common, &common.join(".work"))?;
        ensure_directory(&common, &directory)?;
        let lock_path = directory.join("performance.lock");
        match fs::symlink_metadata(&lock_path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(format!("performance lock path is not a regular file: {}", lock_path.display()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", lock_path.display())),
        }
        let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&lock_path)
            .map_err(|error| format!("{}: {error}", lock_path.display()))?;
        let wait = requested_wait.min(MAX_WAIT);
        let started = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(std::fs::TryLockError::WouldBlock) if started.elapsed() < wait => thread::sleep(RETRY_INTERVAL),
                Err(std::fs::TryLockError::WouldBlock) => return Err(format!("DEFERRED: performance resource is held after {} ms", elapsed_millis(started))),
                Err(std::fs::TryLockError::Error(error)) => return Err(format!("cannot acquire performance resource: {error}")),
            }
        }
        file.set_len(0).and_then(|()| file.seek(SeekFrom::Start(0))).and_then(|_| {
            let acquired = SystemTime::now().duration_since(UNIX_EPOCH).map_err(std::io::Error::other)?.as_millis();
            write!(file, "{{\"owner\":\"aincrad2-gates\",\"pid\":{},\"acquired_unix_millis\":{acquired}}}\n", std::process::id())?;
            file.sync_all()
        }).map_err(|error| format!("{}: {error}", lock_path.display()))?;
        let relative = lock_path.strip_prefix(&common).map_err(|_| "performance lock is outside shared repository root")?;
        Ok(Self { _file: file, path: relative.to_string_lossy().into_owned(), waited_millis: elapsed_millis(started) })
    }
}

fn shared_repository_root(root: &Path) -> Result<PathBuf, String> {
    let mut command = Command::new("git");
    command.args(["rev-parse", "--git-common-dir"]).current_dir(root).stdin(Stdio::null()).stderr(Stdio::piped()).stdout(Stdio::piped());
    let output = command.output().map_err(|error| format!("cannot locate shared git directory: {error}"))?;
    if !output.status.success() {
        return Err(format!("cannot locate shared git directory: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    let value = std::str::from_utf8(&output.stdout).map_err(|_| "git common directory is not UTF-8")?.trim();
    let path = Path::new(value);
    let path = if path.is_absolute() { path.to_path_buf() } else { root.join(path) };
    let common = fs::canonicalize(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    if common.file_name().is_none_or(|name| name != ".git") {
        return Err(format!("unexpected shared git directory: {}", common.display()));
    }
    let workspace = common.parent().ok_or("shared git directory has no workspace parent")?;
    // Git's common directory is shared by linked worktrees even when they are siblings
    // of the main checkout. A filesystem ancestry check would prevent those lanes from
    // taking the shared lease, despite Git having resolved their common repository.
    Ok(workspace.to_path_buf())
}

fn ensure_directory(root: &Path, path: &Path) -> Result<(), String> {
    if !path.starts_with(root) {
        return Err(format!("performance lock path escapes repository: {}", path.display()));
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(format!("performance lock directory is not a real directory: {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => fs::create_dir(path).map_err(|error| format!("{}: {error}", path.display())),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn elapsed_millis(started: Instant) -> u64 {
    started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    #[test]
    fn performance_lease_excludes_a_second_owner_and_releases_on_drop() {
        let common = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join(".work/tmp");
        fs::create_dir_all(&common).unwrap();
        let fixture = common.join(format!("gate-lock-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let root = fixture.join("main");
        let sibling = fixture.join("lane");
        fs::create_dir_all(&root).unwrap();
        let result = std::panic::catch_unwind(|| {
            let output = Command::new("git").args(["init", "--quiet"]).current_dir(&root).output().unwrap();
            assert!(output.status.success());
            let output = Command::new("git")
                .args(["-c", "user.name=Gate Test", "-c", "user.email=gate-test@example.invalid", "-c", "commit.gpgsign=false", "commit", "--quiet", "--allow-empty", "-m", "fixture"])
                .current_dir(&root).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            let output = Command::new("git").args(["worktree", "add", "--quiet", "--detach"])
                .arg(&sibling).arg("HEAD").current_dir(&root).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

            let first = ResourceLease::acquire(&root, Duration::ZERO).unwrap();
            let second = ResourceLease::acquire(&root, Duration::ZERO);
            assert!(matches!(second, Err(error) if error.starts_with("DEFERRED:")));
            let competing_lane = ResourceLease::acquire(&sibling, Duration::ZERO);
            assert!(matches!(competing_lane, Err(error) if error.starts_with("DEFERRED:")));
            drop(first);
            let lane = ResourceLease::acquire(&sibling, Duration::ZERO).unwrap();
            assert!(matches!(ResourceLease::acquire(&root, Duration::ZERO), Err(error) if error.starts_with("DEFERRED:")));
            drop(lane);
            assert!(ResourceLease::acquire(&root, Duration::ZERO).is_ok());
        });
        fs::remove_dir_all(fixture).unwrap();
        if let Err(error) = result { std::panic::resume_unwind(error); }
    }
}
