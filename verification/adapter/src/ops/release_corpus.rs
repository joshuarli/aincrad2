//! The release corpus: recipes that derive negative and control releases from the built
//! release under test, and the check that every one of them is answered as written.
//!
//! A recipe is one JSON line in `verification/corpus/releases/recipes.jsonl`:
//!
//! ```text
//! {"id":"...","why":"...","contracts":["REL-05"],"ops":[...],
//!  "rust":"applied"|"<class>","reader":"applied"|"<class>","steps":[<input>...]}
//! ```
//!
//! `rust` is the class production's loader must answer for the derived directory and
//! `reader` the class the independent reader must answer; `$SEMANTICS`, `$RELEASE_ID` and
//! `$MANIFEST_DIGEST` in a recipe stand for the base release's own values; both are written by hand, never
//! computed. They differ where a refusal needs a pack body the reader does not decode, or
//! where the reader's digest-bound link check meets a non-canonical pack. `steps` are
//! inputs applied after `init` by the conformance run (only for recipes whose two answers
//! agree).
//!
//! Operations (`"op"`): `append`, `truncate`, `overwrite`, `write`, `delete`, `add`,
//! `mkdir`, `symlink`, `swap`, `replace`, `json-set`, `json-delete`, `reformat-json` and
//! `rebind` (refresh lengths, digests, recipe digest and release identifier in the
//! manifest from the files as they now are). The derived directory is a private copy: the
//! base release is never modified.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::ops::release::{evidence_root, inspect_directory};

pub struct Outcome {
    pub id: String,
    pub rust: String,
    pub reader: String,
    pub expected_rust: String,
    pub expected_reader: String,
}

impl Outcome {
    pub fn ok(&self) -> bool {
        self.rust == self.expected_rust && self.reader == self.expected_reader
    }
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("mkdir {}: {e}", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|e| format!("read {}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        std::fs::copy(entry.path(), to.join(entry.file_name()))
            .map_err(|e| format!("copy {}: {e}", entry.path().display()))?;
    }
    Ok(())
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err(format!("odd hex length in {s:?}"));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| format!("{s:?}: {e}")))
        .collect()
}

fn str_of<'a>(op: &'a Value, key: &str) -> Result<&'a str, String> {
    op.get(key).and_then(Value::as_str).ok_or_else(|| format!("operation needs a string `{key}`: {op}"))
}

fn uint_of(op: &Value, key: &str) -> Result<usize, String> {
    op.get(key)
        .and_then(Value::as_u64)
        .map(|n| n as usize)
        .ok_or_else(|| format!("operation needs an unsigned `{key}`: {op}"))
}

fn canonical(v: &Value) -> Result<Vec<u8>, String> {
    a2_release::canonical_json(v).map_err(|e| e.to_string())
}

fn read_value(path: &Path) -> Result<Value, String> {
    serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Applies the manifest digest case mutation to the selected role entry. The emitted JSON
/// remains canonical, while strict manifest decoding rejects the uppercase digest.
fn uppercase_manifest_entry_digest(path: &Path, role: a2_release::PayloadRole) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let manifest: a2_release::ReleaseManifest = a2_release::decode_json(&bytes, "release.json").map_err(|error| error.to_string())?;
    manifest.validate().map_err(|error| error.to_string())?;
    let index = manifest
        .core
        .entries
        .iter()
        .position(|entry| entry.role == role)
        .ok_or_else(|| format!("manifest has no {} entry", role.filename()))?;
    let mut digest = manifest.core.entries[index].blake3.hex().into_bytes();
    let nibble = digest
        .iter()
        .position(|byte| matches!(byte, b'a'..=b'f'))
        .ok_or_else(|| format!("{} digest has no lowercase hexadecimal letter", role.filename()))?;
    digest[nibble] = digest[nibble].to_ascii_uppercase();
    let digest = String::from_utf8(digest).map_err(|error| error.to_string())?;

    let canonical_manifest = a2_release::canonical_json(&manifest).map_err(|error| error.to_string())?;
    let mut value: Value = serde_json::from_slice(&canonical_manifest).map_err(|error| error.to_string())?;
    let entries = value
        .get_mut("core")
        .and_then(|core| core.get_mut("entries"))
        .and_then(Value::as_array_mut)
        .ok_or("manifest has no entries array")?;
    let entry = entries.get_mut(index).ok_or("manifest role order changed during encoding")?;
    entry
        .as_object_mut()
        .ok_or("manifest entry is not an object")?
        .insert("blake3".to_string(), Value::String(digest));
    std::fs::write(path, canonical(&value)?).map_err(|error| error.to_string())
}

fn path_mut<'a>(v: &'a mut Value, steps: &[Value]) -> Result<&'a mut Value, String> {
    let mut cur = v;
    for s in steps {
        cur = match s {
            Value::String(k) => cur.get_mut(k.as_str()).ok_or_else(|| format!("no member {k}"))?,
            Value::Number(n) => {
                let i = n.as_u64().ok_or("index")? as usize;
                cur.get_mut(i).ok_or_else(|| format!("no element {i}"))?
            }
            other => return Err(format!("bad path step {other}")),
        };
    }
    Ok(cur)
}

/// Refreshes the manifest's view of the files as they are now.
fn rebind(dir: &Path, what: &[String]) -> Result<(), String> {
    let has = |w: &str| what.iter().any(|x| x == w);
    let manifest_path = dir.join("release.json");
    let mut manifest = read_value(&manifest_path)?;
    if has("lengths") || has("digests") {
        let entries = manifest["core"]["entries"].as_array_mut().ok_or("manifest has no entries")?;
        for e in entries {
            let name = e["path"].as_str().ok_or("entry path")?.to_string();
            let bytes = std::fs::read(dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
            if has("lengths") {
                e["length_decimal"] = Value::String(bytes.len().to_string());
            }
            if has("digests") {
                e["blake3"] = Value::String(blake3::hash(&bytes).to_hex().to_string());
            }
        }
    }
    if has("recipe") {
        let inputs = read_value(&dir.join("build-inputs.json"))?;
        let digest = blake3::hash(&canonical(&inputs)?).to_hex().to_string();
        manifest["core"]["origin"]["recipe_digest"] = Value::String(digest);
    }
    if has("identity") {
        let mut h = blake3::Hasher::new();
        h.update(b"aincrad2-release-core-v1\0");
        h.update(&canonical(&manifest["core"])?);
        manifest["release_id"] = Value::String(h.finalize().to_hex().to_string());
    }
    std::fs::write(&manifest_path, canonical(&manifest)?).map_err(|e| e.to_string())
}

fn apply(dir: &Path, op: &Value) -> Result<(), String> {
    let name = str_of(op, "op")?;
    let file = |key: &str| -> Result<PathBuf, String> { Ok(dir.join(str_of(op, key)?)) };
    match name {
        "append" => {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(file("file")?).map_err(|e| e.to_string())?;
            f.write_all(&unhex(str_of(op, "hex")?)?).map_err(|e| e.to_string())
        }
        "truncate" => {
            let f = std::fs::OpenOptions::new().write(true).open(file("file")?).map_err(|e| e.to_string())?;
            f.set_len(uint_of(op, "length")? as u64).map_err(|e| e.to_string())
        }
        "overwrite" => {
            let p = file("file")?;
            let mut b = std::fs::read(&p).map_err(|e| e.to_string())?;
            let at = uint_of(op, "offset")?;
            let patch = unhex(str_of(op, "hex")?)?;
            b.get_mut(at..at + patch.len()).ok_or("overwrite beyond the file")?.copy_from_slice(&patch);
            std::fs::write(&p, b).map_err(|e| e.to_string())
        }
        "write" => std::fs::write(file("file")?, str_of(op, "text")?).map_err(|e| e.to_string()),
        "add" => std::fs::write(file("file")?, unhex(str_of(op, "hex")?)?).map_err(|e| e.to_string()),
        "delete" => std::fs::remove_file(file("file")?).map_err(|e| e.to_string()),
        "mkdir" => std::fs::create_dir(file("file")?).map_err(|e| e.to_string()),
        "symlink" => {
            let p = file("file")?;
            let _ = std::fs::remove_file(&p);
            std::os::unix::fs::symlink(str_of(op, "target")?, &p).map_err(|e| e.to_string())
        }
        "pad" => {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(file("file")?).map_err(|e| e.to_string())?;
            let byte = u8::try_from(uint_of(op, "byte")?).map_err(|e| e.to_string())?;
            f.write_all(&vec![byte; uint_of(op, "count")?]).map_err(|e| e.to_string())
        }
        "root-symlink" => {
            std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(str_of(op, "target")?, dir).map_err(|e| e.to_string())
        }
        "uppercase-manifest-digest" => {
            let p = file("file")?;
            if p.file_name() != Some(std::ffi::OsStr::new("release.json")) {
                return Err("uppercase-manifest-digest requires release.json".to_string());
            }
            let role = serde_json::from_value::<a2_release::PayloadRole>(Value::String(str_of(op, "role")?.to_string()))
                .map_err(|error| format!("unsupported manifest digest role: {error}"))?;
            uppercase_manifest_entry_digest(&p, role)
        }
        "splice-repeat" => {
            let p = file("file")?;
            let b = std::fs::read(&p).map_err(|e| e.to_string())?;
            let (at, remove) = (uint_of(op, "offset")?, uint_of(op, "remove")?);
            if at + remove > b.len() {
                return Err("splice beyond the file".to_string());
            }
            let unit = unhex(str_of(op, "unit_hex")?)?;
            let mut out = b[..at].to_vec();
            out.extend_from_slice(&unhex(str_of(op, "head_hex")?)?);
            for _ in 0..uint_of(op, "count")? {
                out.extend_from_slice(&unit);
            }
            out.extend_from_slice(&b[at + remove..]);
            std::fs::write(&p, out).map_err(|e| e.to_string())
        }
        "swap" => {
            let (a, b) = (file("a")?, file("b")?);
            let (ab, bb) = (std::fs::read(&a).map_err(|e| e.to_string())?, std::fs::read(&b).map_err(|e| e.to_string())?);
            std::fs::write(&a, bb).map_err(|e| e.to_string())?;
            std::fs::write(&b, ab).map_err(|e| e.to_string())
        }
        "replace" => {
            let p = file("file")?;
            let find = str_of(op, "find")?;
            let with = str_of(op, "with")?;
            let text = String::from_utf8(std::fs::read(&p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            if !text.contains(find) {
                return Err(format!("{find:?} not found in {}", p.display()));
            }
            std::fs::write(&p, text.replacen(find, with, 1)).map_err(|e| e.to_string())
        }
        "json-set" | "json-delete" => {
            let p = file("file")?;
            let mut v = read_value(&p)?;
            let Some(steps) = op.get("path").and_then(Value::as_array) else {
                return Err("operation needs a `path` array".to_string());
            };
            let (last, parent) = steps.split_last().ok_or("empty path")?;
            let target = path_mut(&mut v, parent)?;
            if name == "json-set" {
                let value = op.get("value").cloned().ok_or("json-set needs a `value`")?;
                match (target, last) {
                    (Value::Object(m), Value::String(k)) => {
                        m.insert(k.clone(), value);
                    }
                    (Value::Array(a), Value::Number(n)) => {
                        let i = n.as_u64().ok_or("index")? as usize;
                        *a.get_mut(i).ok_or("no such element")? = value;
                    }
                    _ => return Err("bad set path".to_string()),
                }
            } else {
                match (target, last) {
                    (Value::Object(m), Value::String(k)) => {
                        m.remove(k).ok_or("no such member")?;
                    }
                    (Value::Array(a), Value::Number(n)) => {
                        let i = n.as_u64().ok_or("index")? as usize;
                        if i >= a.len() {
                            return Err("no such element".to_string());
                        }
                        a.remove(i);
                    }
                    _ => return Err("bad delete path".to_string()),
                }
            }
            std::fs::write(&p, canonical(&v)?).map_err(|e| e.to_string())
        }
        "patch" => {
            let p = file("file")?;
            let b = std::fs::read(&p).map_err(|e| e.to_string())?;
            let find = str_of(op, "find")?.as_bytes();
            let at = b.windows(find.len()).position(|w| w == find).ok_or("patch target not found")?;
            let mut out = b[..at].to_vec();
            out.extend_from_slice(&unhex(str_of(op, "hex")?)?);
            out.extend_from_slice(&b[at + find.len()..]);
            std::fs::write(&p, out).map_err(|e| e.to_string())
        }
        "splice" => {
            let p = file("file")?;
            let b = std::fs::read(&p).map_err(|e| e.to_string())?;
            let (at, remove) = (uint_of(op, "offset")?, uint_of(op, "remove")?);
            if at + remove > b.len() {
                return Err("splice beyond the file".to_string());
            }
            let mut out = b[..at].to_vec();
            out.extend_from_slice(&unhex(str_of(op, "hex")?)?);
            out.extend_from_slice(&b[at + remove..]);
            std::fs::write(&p, out).map_err(|e| e.to_string())
        }
        "duplicate-element" => {
            let p = file("file")?;
            let mut v = read_value(&p)?;
            let steps = op.get("path").and_then(Value::as_array).ok_or("path")?;
            let (last, parent) = steps.split_last().ok_or("empty path")?;
            let i = last.as_u64().ok_or("index")? as usize;
            let Value::Array(a) = path_mut(&mut v, parent)? else { return Err("not an array".to_string()) };
            let copy = a.get(i).cloned().ok_or("no such element")?;
            a.insert(i + 1, copy);
            std::fs::write(&p, canonical(&v)?).map_err(|e| e.to_string())
        }
        "swap-elements" => {
            let p = file("file")?;
            let mut v = read_value(&p)?;
            let steps = op.get("path").and_then(Value::as_array).ok_or("path")?;
            let (i, j) = (uint_of(op, "i")?, uint_of(op, "j")?);
            let Value::Array(a) = path_mut(&mut v, steps)? else { return Err("not an array".to_string()) };
            a.swap(i, j);
            std::fs::write(&p, canonical(&v)?).map_err(|e| e.to_string())
        }
        "reformat-json" => {
            let p = file("file")?;
            let v = read_value(&p)?;
            std::fs::write(&p, serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        }
        "retune-profile" => retune_profile(dir),
        "calibration-stamp" => calibration_stamp(dir, str_of(op, "scope")?),
        "edit-battle" => edit_battle(dir, str_of(op, "edit")?, uint_of(op, "index")?, uint_of(op, "value")?),
        "edit-world" => edit_world(dir, str_of(op, "edit")?, uint_of(op, "index")?, uint_of(op, "value")?),
        "rebind" => {
            let what: Vec<String> = op
                .get("what")
                .and_then(Value::as_array)
                .ok_or("rebind needs `what`")?
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect();
            rebind(dir, &what)
        }
        other => Err(format!("unknown operation {other}")),
    }
}

/// Rewrites the effective profile so it no longer describes the packs: the remedy grade
/// floor, which the world pack freezes, is raised by one, and every identity the profile
/// feeds (calibration digest, identity bytes, profile digest, the recipe's calibration
/// digest) is recomputed so the release stays self-consistent.
fn retune_profile(dir: &Path) -> Result<(), String> {
    let path = dir.join("effective-calibration.json");
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let mut cal: a2_release::EffectiveCalibration =
        a2_release::decode_json(&bytes, "effective-calibration.json").map_err(|e| e.to_string())?;
    let floor = &mut cal.profile.controls.remedy_grade_floor;
    *floor = floor.checked_add(1).ok_or("remedy grade floor at its maximum")?;
    let borrowed = cal.profile.borrowed();
    let identity = borrowed.identity_bytes();
    cal.calibration_digest = a2_release::Digest::of(&identity);
    cal.calibration_identity_hex = identity.iter().map(|b| format!("{b:02x}")).collect();
    cal.calibration_description = format!("{borrowed:#?}");
    cal.profile_digest = a2_release::calibration_profile_digest(&cal.profile).map_err(|e| e.to_string())?;
    std::fs::write(&path, a2_release::canonical_json(&cal).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let inputs_path = dir.join("build-inputs.json");
    let mut inputs = read_value(&inputs_path)?;
    inputs["calibration_digest"] = Value::String(cal.calibration_digest.hex());
    std::fs::write(&inputs_path, canonical(&inputs)?).map_err(|e| e.to_string())
}

/// Removes or changes the calibration stamp the world and battle packs carry, and
/// re-binds everything that names the changed packs by fingerprint. `scope`: `both`
/// removes it from both packs; `differ` changes the battle pack's stamp only.
fn calibration_stamp(dir: &Path, scope: &str) -> Result<(), String> {
    let read = |name: &str| std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let path = a2_base::calibration::SOURCE_PATH;
    let mut world = a2_content::Content::from_bytes(&read("content.pack")?).map_err(|e| e.to_string())?;
    let mut battle = a2_battle::BattlePack::from_bytes(&read("battle.pack")?).map_err(|e| e.to_string())?;
    match scope {
        "both" => {
            world.meta.sources.retain(|s| s.path != path);
            battle.sources.retain(|(s, _)| s != path);
        }
        "differ" => {
            let entry = battle.sources.iter_mut().find(|(s, _)| s == path).ok_or("the battle pack has no stamp")?;
            entry.1 = [0; 32];
        }
        other => return Err(format!("unknown stamp scope {other}")),
    }
    relink(dir, world.to_bytes(), Some(battle.to_bytes()))?;
    Ok(())
}

/// Changes one decoded field of the world pack and re-binds every pack and document that
/// names the world by fingerprint. `edit`: `location-id`, `edge-id`, `edge-to`, `level-min`.
fn edit_world(dir: &Path, edit: &str, index: usize, value: usize) -> Result<(), String> {
    let mut world = a2_content::Content::from_bytes(&std::fs::read(dir.join("content.pack")).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let v16 = u16::try_from(value).map_err(|e| e.to_string())?;
    match edit {
        "location-id" => world.locations.get_mut(index).ok_or("no such location")?.id = a2_base::ids::LocationId(v16),
        "edge-id" => world.edges.get_mut(index).ok_or("no such edge")?.id = a2_base::ids::EdgeId(v16),
        "edge-to" => world.edges.get_mut(index).ok_or("no such edge")?.to = a2_base::ids::LocationId(v16),
        "level-min" => world.locations.get_mut(index).ok_or("no such location")?.level_min = v16,
        other => return Err(format!("unknown world edit {other}")),
    }
    relink(dir, world.to_bytes(), None)
}

/// Changes one decoded field of the battle pack and re-binds the packs and report that
/// name it by fingerprint. `edit`: `drop-mirror` (species `index` stops naming its monster),
/// `parent` (part 0 of body `index` takes parent `value`), `integrity` (part 0 of body
/// `index` takes integrity `value`), `cycle` (parts 0 and 1 of body `index` name each other),
/// `boss-species` (bridge boss `index` takes species `value`).
fn edit_battle(dir: &Path, edit: &str, index: usize, value: usize) -> Result<(), String> {
    let mut battle = a2_battle::BattlePack::from_bytes(&std::fs::read(dir.join("battle.pack")).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let part = |b: &mut a2_battle::BattlePack, body: usize, part: usize| -> Result<(), String> {
        b.bodies.get(body).and_then(|p| p.parts.get(part)).map(|_| ()).ok_or_else(|| "no such part".to_string())
    };
    match edit {
        "drop-mirror" => {
            let named: Vec<usize> =
                battle.species.iter().enumerate().filter(|(_, s)| s.mirrors.is_some()).map(|(i, _)| i).collect();
            let at = *named.get(index).ok_or("no such mirrored species")?;
            battle.species[at].mirrors = None;
        }
        "parent" => {
            part(&mut battle, index, 0)?;
            battle.bodies[index].parts[0].parent = Some(a2_battle::PartId(u8::try_from(value).map_err(|e| e.to_string())?));
        }
        "integrity" => {
            part(&mut battle, index, 0)?;
            battle.bodies[index].parts[0].integrity = i32::try_from(value).map_err(|e| e.to_string())? - 1;
        }
        "cycle" => {
            part(&mut battle, index, 1)?;
            battle.bodies[index].parts[0].parent = Some(a2_battle::PartId(1));
            battle.bodies[index].parts[1].parent = Some(a2_battle::PartId(0));
        }
        "boss-species" => {
            let bridge = battle.bridge.as_mut().ok_or("battle pack has no bridge")?;
            let boss = bridge.bosses.get_mut(index).ok_or("no such bridge boss")?;
            boss.species = a2_battle::ids::SpeciesId(u16::try_from(value).map_err(|e| e.to_string())?);
        }
        other => return Err(format!("unknown battle edit {other}")),
    }
    let world = std::fs::read(dir.join("content.pack")).map_err(|e| e.to_string())?;
    relink(dir, world, Some(battle.to_bytes()))
}

/// Writes a new world pack (and optionally battle pack) and re-binds the packs and the
/// report that name them by fingerprint.
fn relink(dir: &Path, world_bytes: Vec<u8>, battle_bytes: Option<Vec<u8>>) -> Result<(), String> {
    let read = |name: &str| std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let write = |name: &str, bytes: Vec<u8>| std::fs::write(dir.join(name), bytes).map_err(|e| format!("{name}: {e}"));
    let battle_bytes = match battle_bytes {
        Some(b) => b,
        None => read("battle.pack")?,
    };
    let (world_fp, battle_fp) = (blake3::hash(&world_bytes), blake3::hash(&battle_bytes));
    write("content.pack", world_bytes)?;
    write("battle.pack", battle_bytes)?;
    let mut narration = a2_battle_text::NarrationPack::from_bytes(&read("battle-text.pack")?).map_err(|e| e.to_string())?;
    narration.battle = *battle_fp.as_bytes();
    write("battle-text.pack", narration.to_bytes())?;
    let mut story = a2_story::StoryPack::from_bytes(&read("story.pack")?).map_err(|e| e.to_string())?;
    story.world_fingerprint = *world_fp.as_bytes();
    write("story.pack", story.to_bytes())?;
    let mut codex = a2_content::codex::CodexPack::from_bytes(&read("codex.pack")?).map_err(|e| e.to_string())?;
    codex.world_fingerprint = *world_fp.as_bytes();
    write("codex.pack", codex.to_bytes())?;
    let mut telling = a2_content::telling::TellingPack::from_bytes(&read("telling.pack")?).map_err(|e| e.to_string())?;
    telling.world_fingerprint = *world_fp.as_bytes();
    write("telling.pack", telling.to_bytes())?;
    let cal_path = dir.join("effective-calibration.json");
    let mut cal = read_value(&cal_path)?;
    cal["world_fingerprint"] = Value::String(world_fp.to_hex().to_string());
    cal["battle_fingerprint"] = Value::String(battle_fp.to_hex().to_string());
    std::fs::write(&cal_path, canonical(&cal)?).map_err(|e| e.to_string())
}

/// Derives `id` under `out` from `base` by `ops`. The result is a fresh private copy.
pub fn materialize(base: &Path, out: &Path, id: &str, ops: &[Value]) -> Result<PathBuf, String> {
    let dir = out.join(id);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(dir.with_extension("moved"));
    copy_dir(base, &dir)?;
    for op in ops {
        apply(&dir, op).map_err(|e| format!("{id}: {op}: {e}"))?;
    }
    Ok(dir)
}

/// The class of an `init` reply, from the oracle's record: `applied` or the refusal class.
fn reply_class(line: &str) -> String {
    match crate::wire2::parse_reply(line) {
        Ok(crate::wire2::Reply::Record(r)) => match r.result {
            crate::wire::ResultClass::Applied(_) => "applied".to_string(),
            crate::wire::ResultClass::Refused(c) => c,
            other => format!("unexpected:{}", crate::wire::encode_result(&other)),
        },
        Ok(crate::wire2::Reply::Error { code, .. }) => format!("protocol-error:{code}"),
        Err(code) => format!("unparseable:{code}"),
    }
}

pub struct Report {
    pub outcomes: Vec<Outcome>,
    /// Conformance cases for the recipes on which production and reader agree.
    pub cases: Vec<String>,
}

/// Materializes every recipe, asks production and the oracle, and compares each answer
/// with the class the recipe states.
pub fn run(base_rel: &str, out_rel: &str, recipes: &str, oracle: &Path) -> Result<Report, String> {
    run_with_evidence_root(&evidence_root(), base_rel, out_rel, recipes, oracle)
}

pub(crate) fn run_with_evidence_root(
    root: &Path,
    base_rel: &str,
    out_rel: &str,
    recipes: &str,
    oracle: &Path,
) -> Result<Report, String> {
    let base = root.join(base_rel);
    let out = root.join(out_rel);
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let (semantics, release_id, manifest_digest) = {
        let m = read_value(&base.join("release.json"))?;
        let text = |v: &Value, what: &str| -> Result<String, String> {
            v.as_str().map(str::to_string).ok_or_else(|| format!("the base manifest has no {what}"))
        };
        let bytes = std::fs::read(base.join("release.json")).map_err(|e| e.to_string())?;
        (
            text(&m["core"]["engine_requirement"]["semantics_source_id"], "semantics source id")?,
            text(&m["release_id"], "release id")?,
            blake3::hash(&bytes).to_hex().to_string(),
        )
    };
    let mut recipes_v = Vec::new();
    for (n, line) in recipes.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let v: Value = serde_json::from_str(
            &line
                .replace("$SEMANTICS", &semantics)
                .replace("$RELEASE_ID", &release_id)
                .replace("$MANIFEST_DIGEST", &manifest_digest),
        )
            .map_err(|e| format!("recipe {}: {e}", n + 1))?;
        recipes_v.push(v);
    }
    let mut ids = Vec::new();
    let mut requests = Vec::new();
    let mut rust = Vec::new();
    for r in &recipes_v {
        let id = str_of(r, "id")?.to_string();
        let ops = r.get("ops").and_then(Value::as_array).ok_or_else(|| format!("{id}: no ops"))?;
        let dir = materialize(&base, &out, &id, ops)?;
        rust.push(match inspect_directory(&dir) {
            Ok(_) => "applied".to_string(),
            Err(class) => class,
        });
        requests.push(format!(
            "{{\"v\":2,\"kind\":\"init\",\"id\":\"{id}\",\"profile\":\"reference-v1\",\"domain\":\"release\",\"params\":{{\"release\":\"{out_rel}/{id}\",\"schema\":\"release.params/1\"}}}}"
        ));
        ids.push(id);
    }
    let (replies, _) = crate::oracle::exchange(oracle, &requests)?;
    if replies.len() != requests.len() {
        return Err(format!("the oracle answered {} of {} requests", replies.len(), requests.len()));
    }
    let mut outcomes = Vec::new();
    let mut cases = Vec::new();
    for (i, r) in recipes_v.iter().enumerate() {
        let exp_rust = str_of(r, "rust")?.to_string();
        let exp_reader = str_of(r, "reader")?.to_string();
        let reader = reply_class(&replies[i]);
        let o = Outcome { id: ids[i].clone(), rust: rust[i].clone(), reader, expected_rust: exp_rust, expected_reader: exp_reader };
        if o.ok() && o.rust == o.reader {
            let steps = r.get("steps").cloned().unwrap_or(Value::Array(Vec::new()));
            let steps: Vec<Value> = steps
                .as_array()
                .ok_or("steps")?
                .iter()
                .map(|s| serde_json::json!({"input": s, "random": []}))
                .collect();
            let params = serde_json::json!({"release": format!("{out_rel}/{}", ids[i]), "schema": "release.params/1"});
            cases.push(format!(
                "{{\"id\":\"rel-{}\",\"profile\":\"reference-v1\",\"domain\":\"release\",\"params\":{params},\"steps\":{}}}",
                ids[i],
                Value::Array(steps)
            ));
        }
        outcomes.push(o);
    }
    Ok(Report { outcomes, cases })
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_release::{Digest, EngineDescriptor, OriginClass, PayloadEntry, PayloadRole, ReleaseCore, ReleaseManifest, ReleaseOrigin};
    use std::sync::atomic::{AtomicU64, Ordering};

    fn scratch_dir() -> PathBuf {
        static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let base = root.join(".work/tmp");
        std::fs::create_dir_all(&base).expect("create ignored test scratch root");
        let path = base.join(format!("release-corpus-{}-{}", std::process::id(), NEXT_DIR.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).expect("create isolated test scratch directory");
        path
    }

    fn manifest_with_non_c_prefixed_build_digest() -> ReleaseManifest {
        let build_digest = Digest::parse(&format!("ee9c{}", "0".repeat(60))).expect("fixture digest");
        let other_digest = Digest::parse(&"1".repeat(64)).expect("fixture digest");
        let entries = PayloadRole::ALL.into_iter().map(|role| PayloadEntry {
            role,
            path: role.filename().to_string(),
            length_decimal: "0".to_string(),
            blake3: if role == PayloadRole::BuildInputs { build_digest } else { other_digest },
            format_version: role.format_version(),
        }).collect();
        ReleaseManifest::new(ReleaseCore {
            engine_requirement: EngineDescriptor::current(),
            origin: ReleaseOrigin { class: OriginClass::Authored, recipe_digest: Digest::of(b"recipe") },
            entries,
        }).expect("valid release manifest fixture")
    }

    // World decode faults precede cross-pack links, and trailing bytes keep their own role-specific class.
    #[test]
    fn pack_body_refusal_recipes_pin_role_specific_reader_classes() {
        let recipes = include_str!("../../../corpus/releases/recipes.jsonl");
        for (id, class) in [
            ("decode-limit-container-world", "decode-limit-exceeded-world"),
            ("pack-trailing-battle", "trailing-pack-data-battle"),
        ] {
            let recipe = recipes
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).expect("release recipe JSON"))
                .find(|recipe| recipe.get("id").and_then(Value::as_str) == Some(id))
                .unwrap_or_else(|| panic!("release recipe {id} is present"));
            assert_eq!(recipe.get("rust").and_then(Value::as_str), Some(class), "{id} Native expectation");
            assert_eq!(recipe.get("reader").and_then(Value::as_str), Some(class), "{id} reader expectation");
        }
    }

    #[test]
    fn release_register_rejects_original_rel10_duplicates_and_loads_consolidated_file() {
        let canonical = include_str!("../../../contracts/release.json");
        let original_duplicate = canonical.replacen(
            "\"id\": \"REL-10\",",
            concat!(
                "\"assumptions\": [],\n",
                "   \"cases\": [\n",
                "    \"recipe retain-after-change (source directory moved after verification: no recompilation, no fallback)\"\n",
                "   ],\n",
                "   \"depends\": [],\n",
                "   \"evidence\": [\n",
                "    \"model-proof\",\n",
                "    \"conformance\"\n",
                "   ],\n",
                "   \"formal\": [],\n",
                "   \"gaps\": [\n",
                "    \"the compiler-free consumer graph (crates/worldlab/tests/consumer_graph.rs) is production's own test; no model statement yet (next tranche)\"\n",
                "   ],\n",
                "   \"history\": [\n",
                "    \"tranche R1a: reader, driver, corpus, model theorems and mutations run; statuses from the runs of the commands in cases\"\n",
                "   ],\n",
                "   \"id\": \"REL-10\","
            ),
            1,
        );
        assert!(a2_release::decode_json::<crate::registers::ContractFile>(
            original_duplicate.as_bytes(),
            "verification/contracts/release.json"
        )
        .is_err());

        let register = a2_release::decode_json::<crate::registers::ContractFile>(
            canonical.as_bytes(),
            "verification/contracts/release.json",
        )
        .expect("consolidated release register has unique object keys");
        let rel10 = register.entries.iter().find(|entry| entry.id == "REL-10").expect("REL-10 exists");
        assert_eq!(
            rel10.statement,
            "Loading introduces no calibration change, RNG use, scheduling or hidden source fallback."
        );
        assert_eq!(rel10.status.len(), 2);
        assert!(rel10.status.values().all(|status| *status == crate::status::Status::Inconclusive));
        assert_eq!(rel10.formal.len(), 2);
        assert_eq!(rel10.witnesses.len(), 2);
    }

    #[test]
    fn replace_operation_remains_literal_for_release_manifest() {
        let dir = scratch_dir();
        let path = dir.join("release.json");
        let manifest = manifest_with_non_c_prefixed_build_digest();
        let original = a2_release::canonical_json(&manifest).expect("encode fixture manifest");
        std::fs::write(&path, &original).expect("write fixture manifest");

        let operation = serde_json::json!({
            "op": "replace",
            "file": "release.json",
            "find": "\"blake3\":\"c",
            "with": "\"blake3\":\"C"
        });
        assert!(apply(&dir, &operation).is_err(), "literal replacement should fail when its text is absent");
        assert_eq!(std::fs::read(&path).expect("read untouched manifest"), original);
        std::fs::remove_dir_all(&dir).expect("remove test scratch directory");
    }

    #[test]
    fn manifest_digest_uppercase_uses_explicit_role_and_stays_canonical() {
        let dir = scratch_dir();
        let path = dir.join("release.json");
        let manifest = manifest_with_non_c_prefixed_build_digest();
        let original = a2_release::canonical_json(&manifest).expect("encode fixture manifest");
        std::fs::write(&path, original).expect("write fixture manifest");

        let operation = serde_json::json!({
            "op": "uppercase-manifest-digest",
            "file": "release.json",
            "role": "build-inputs"
        });
        apply(&dir, &operation).expect("mutate the explicitly selected role digest");

        let bytes = std::fs::read(&path).expect("read mutated manifest");
        let value: Value = serde_json::from_slice(&bytes).expect("mutated JSON remains valid");
        let entries = value["core"]["entries"].as_array().expect("manifest entries");
        let build_entry = entries.iter().find(|entry| entry["role"] == "build-inputs").expect("build-inputs entry");
        assert_eq!(build_entry["blake3"], format!("Ee9c{}", "0".repeat(60)));
        for (expected, actual) in manifest.core.entries.iter().zip(entries) {
            let digest = if expected.role == PayloadRole::BuildInputs {
                format!("Ee9c{}", "0".repeat(60))
            } else {
                expected.blake3.hex()
            };
            assert_eq!(actual["blake3"], digest, "only the selected role digest changes");
        }
        assert_eq!(bytes, canonical(&value).expect("canonical mutated JSON"));
        assert!(a2_release::decode_json::<ReleaseManifest>(&bytes, "release.json").is_err(), "uppercase digest must remain a strict-schema refusal");
        let unsupported_role = serde_json::json!({
            "op": "uppercase-manifest-digest",
            "file": "release.json",
            "role": "unrecognized"
        });
        assert!(apply(&dir, &unsupported_role).is_err(), "unknown roles must be rejected");
        assert_eq!(std::fs::read(&path).expect("read manifest after rejected role"), bytes);
        std::fs::remove_dir_all(&dir).expect("remove test scratch directory");
    }
}
