//! Cardinal, the content compiler (`docs/mvp/content-cardinal.md`).
//!
//! M0: parses every `.kdl` file in a pack directory (syntax only) and records
//! source hashes in the pack envelope. Schemas, `ids.lock`, validation and
//! tables arrive in M1.

use std::path::Path;

use a2_content::{Content, PACK_FORMAT, PackMeta, SourceFile};
use miette::{IntoDiagnostic, Result, WrapErr};

/// Compiles the pack in `dir` (e.g. `content/floor1`).
pub fn compile(dir: &Path) -> Result<Content> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "kdl"))
        .collect();
    files.sort(); // deterministic pack regardless of directory order

    let mut sources = Vec::with_capacity(files.len());
    for path in &files {
        // normalize line endings so a CRLF checkout fingerprints identically
        let text = std::fs::read_to_string(path)
            .into_diagnostic()?
            .replace("\r\n", "\n");
        let _doc: kdl::KdlDocument = text
            .parse()
            .map_err(|e: kdl::KdlError| miette::Report::new(e).with_source_code(text.clone()))
            .wrap_err_with(|| format!("parsing {}", path.display()))?;
        let rel = path
            .strip_prefix(dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        sources.push(SourceFile {
            path: rel,
            blake3: *blake3::hash(text.as_bytes()).as_bytes(),
        });
    }

    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Content {
        meta: PackMeta {
            name,
            format: PACK_FORMAT,
            sources,
        },
    })
}
