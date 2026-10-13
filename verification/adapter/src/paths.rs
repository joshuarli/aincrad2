//! Where evidence is written. Lane worktrees share one root so retained results are in
//! one place: `A2_EVIDENCE`, else `<primary repo root>/.work/evidence`, found through
//! the git common directory (the primary checkout's `.git`).

use std::path::{Path, PathBuf};
use std::process::Command;

pub fn evidence_root(repo_root: &Path) -> Result<PathBuf, String> {
    if let Some(v) = std::env::var_os("A2_EVIDENCE") {
        return Ok(PathBuf::from(v));
    }
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .map_err(|e| format!("cannot run git to find the primary repository: {e}"))?;
    if !out.status.success() {
        return Err("git rev-parse --git-common-dir failed; set A2_EVIDENCE".to_string());
    }
    let common = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    let primary = common
        .parent()
        .ok_or_else(|| format!("git common dir {} has no parent", common.display()))?;
    Ok(primary.join(".work/evidence"))
}
