use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const OWNER_MARKER: &str = "aincrad2-gate-run-v1";
const RETAINED_RUNS: usize = 50;

pub struct RunDirectory {
    pub id: String,
    pub path: PathBuf,
    pub relative: String,
}

impl RunDirectory {
    pub fn create(root: &Path) -> Result<Self, String> {
        let runs = root.join(".work/gates/runs");
        ensure_directory(root, &root.join(".work"))?;
        ensure_directory(root, &root.join(".work/gates"))?;
        ensure_directory(root, &runs)?;
        let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|error| error.to_string())?.as_millis();
        let mut selected = None;
        for nonce in 0..32u32 {
            let id = format!("g-{millis}-{}-{nonce}", std::process::id());
            let path = runs.join(&id);
            match fs::create_dir(&path) {
                Ok(()) => { selected = Some((id, path)); break; }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(format!("{}: {error}", path.display())),
            }
        }
        let (id, path) = selected.ok_or("could not allocate a unique gate run directory")?;
        if let Err(error) = write_new(&path.join(".owner"), OWNER_MARKER.as_bytes()) {
            let _ = fs::remove_dir(&path);
            return Err(error);
        }
        if let Err(error) = prune(root, &runs) {
            let _ = fs::remove_dir_all(&path);
            return Err(error);
        }
        Ok(Self { relative: format!(".work/gates/runs/{id}"), id, path })
    }

    pub fn log_path(&self, id: &str, phase: &str) -> Result<(PathBuf, String), String> {
        if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'/')) {
            return Err(format!("invalid gate case id {id:?}"));
        }
        if !phase.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
            return Err(format!("invalid log phase {phase:?}"));
        }
        let name = format!("{}.{}.log", id.replace('/', "--"), phase);
        Ok((self.path.join(&name), format!("{}/{name}", self.relative)))
    }

    pub fn write_summary(&self, bytes: &[u8]) -> Result<(), String> {
        let temp = self.path.join("run.json.tmp");
        let destination = self.path.join("run.json");
        write_new(&temp, bytes)?;
        fs::rename(&temp, &destination).map_err(|error| format!("{}: {error}", destination.display()))?;
        File::open(&self.path).and_then(|directory| directory.sync_all()).map_err(|error| format!("{}: {error}", self.path.display()))?;
        Ok(())
    }
}

pub fn latest_runs(root: &Path) -> Result<Vec<(String, serde_json::Value)>, String> {
    let runs = root.join(".work/gates/runs");
    let metadata = match fs::symlink_metadata(&runs) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", runs.display())),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!("gate run root is not a real directory: {}", runs.display()));
    }
    let entries = fs::read_dir(&runs).map_err(|error| format!("{}: {error}", runs.display()))?;
    let mut results = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            continue;
        }
        if !is_owned_directory(&path) {
            continue;
        }
        let summary_path = path.join("run.json");
        let summary_metadata = match fs::symlink_metadata(&summary_path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => metadata,
            _ => continue,
        };
        if summary_metadata.len() > 4 * 1024 * 1024 {
            return Err(format!("gate run summary is unexpectedly large: {}", summary_path.display()));
        }
        let text = fs::read_to_string(&summary_path).map_err(|error| format!("{}: {error}", summary_path.display()))?;
        let value = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", summary_path.display()))?;
        results.push((entry.file_name().to_string_lossy().into_owned(), value));
    }
    results.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(results)
}

fn ensure_directory(root: &Path, path: &Path) -> Result<(), String> {
    if !path.starts_with(root) {
        return Err(format!("gate artifact path escapes workspace: {}", path.display()));
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(format!("gate artifact path is not a real directory: {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|error| format!("{}: {error}", path.display()))
        }
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    file.write_all(bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    file.sync_all().map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(())
}

fn is_owned_directory(path: &Path) -> bool {
    let marker = path.join(".owner");
    let Ok(metadata) = fs::symlink_metadata(&marker) else { return false };
    metadata.is_file() && !metadata.file_type().is_symlink() && metadata.len() == OWNER_MARKER.len() as u64
        && fs::read_to_string(marker).ok().as_deref() == Some(OWNER_MARKER)
}

fn prune(root: &Path, runs: &Path) -> Result<(), String> {
    let mut owned = Vec::new();
    for entry in fs::read_dir(runs).map_err(|error| format!("{}: {error}", runs.display()))? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            continue;
        }
        if entry.file_name().to_string_lossy().starts_with("g-") && is_owned_directory(&path) {
            owned.push((entry.file_name(), path));
        }
    }
    owned.sort_by(|left, right| left.0.cmp(&right.0));
    let remove_count = owned.len().saturating_sub(RETAINED_RUNS);
    for (_, path) in owned.into_iter().take(remove_count) {
        if !path.starts_with(root) {
            return Err(format!("gate retention path escapes workspace: {}", path.display()));
        }
        fs::remove_dir_all(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(())
}
