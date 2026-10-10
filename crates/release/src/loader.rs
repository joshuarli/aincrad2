use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;
use a2_base::decode::DecodeBudget;
use a2_battle::BattlePack;
use a2_battle_text::NarrationPack;
use a2_content::{Content, codex::CodexPack, telling::TellingPack};
use a2_story::{Program, StoryPack};
use serde::Serialize;
use crate::*;

#[derive(Clone)]
pub struct LoadedPacks {
    content: Arc<Content>, battle: Arc<BattlePack>, narration: Arc<NarrationPack>,
    story: Arc<StoryPack>, story_program: Arc<Program>, codex: Arc<CodexPack>, telling: Arc<TellingPack>,
}
impl LoadedPacks {
    pub fn new(mut content: Content, battle: BattlePack, narration: NarrationPack, story: StoryPack, codex: CodexPack, telling: TellingPack) -> Result<Self, ReleaseError> {
        let world_error = |message| ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::World), message };
        content.validate_integrity().map_err(world_error)?;
        content.resolve_runtime().map_err(world_error)?;
        content.validate_runtime_cache().map_err(world_error)?;
        content.validate_runtime().map_err(world_error)?;
        battle.validate_runtime().map_err(|message| ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::Battle), message })?;
        crate::validate_world_battle(&content, &battle)?;
        let fingerprint = content.fingerprint();
        let battle_fingerprint = battle.fingerprint();
        if narration.battle != battle_fingerprint { return Err(ReleaseError::PackLinkMismatch { message: format!("{} battle fingerprint {}, expected {}", PayloadRole::Narration.filename(), Digest::from(narration.battle), Digest::from(battle_fingerprint)) }); }
        for (role, observed) in [(PayloadRole::Story, story.world_fingerprint), (PayloadRole::Codex, codex.world_fingerprint), (PayloadRole::Telling, telling.world_fingerprint)] {
            if observed != fingerprint { return Err(ReleaseError::PackLinkMismatch { message: format!("{} world fingerprint {}, expected {}", role.filename(), Digest::from(observed), Digest::from(fingerprint)) }); }
        }
        crate::presentation::validate_presentation(&content, &battle, &narration, &story, &codex, &telling)
            .map_err(|message| ReleaseError::InvalidRuntimeContent { role: None, message })?;
        let story_program = story.program().map_err(|error| ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::Story), message: error.to_string() })?;
        Ok(Self { content: Arc::new(content), battle: Arc::new(battle), narration: Arc::new(narration), story: Arc::new(story), story_program: Arc::new(story_program), codex: Arc::new(codex), telling: Arc::new(telling) })
    }
    pub fn content(&self) -> &Arc<Content> { &self.content }
    pub fn battle(&self) -> &Arc<BattlePack> { &self.battle }
    pub fn narration(&self) -> &Arc<NarrationPack> { &self.narration }
    pub fn story(&self) -> &Arc<StoryPack> { &self.story }
    pub fn story_program(&self) -> &Arc<Program> { &self.story_program }
    pub fn codex(&self) -> &Arc<CodexPack> { &self.codex }
    pub fn telling(&self) -> &Arc<TellingPack> { &self.telling }
}

#[derive(Clone, Serialize)]
pub struct InspectedRelease {
    manifest: ReleaseManifest,
    build_inputs: BuildInputs,
    effective_calibration: EffectiveCalibration,
    decode_usage: DecodeUsage,
    #[serde(skip)] packs: LoadedPacks,
    #[serde(skip)] payloads: BTreeMap<PayloadRole, Arc<[u8]>>,
    #[serde(skip)] manifest_bytes: Arc<[u8]>,
}
impl InspectedRelease {
    pub fn manifest(&self) -> &ReleaseManifest { &self.manifest }
    pub fn manifest_digest(&self) -> Digest { Digest::of(&self.manifest_bytes) }
    pub fn id(&self) -> Digest { self.manifest.release_id }
    pub fn packs(&self) -> &LoadedPacks { &self.packs }
    pub fn build_inputs(&self) -> &BuildInputs { &self.build_inputs }
    pub fn effective_calibration(&self) -> &EffectiveCalibration { &self.effective_calibration }
    pub fn decode_usage(&self) -> DecodeUsage { self.decode_usage }
    pub fn payload_bytes(&self, role: PayloadRole) -> &[u8] { &self.payloads[&role] }
    pub fn manifest_bytes(&self) -> &[u8] { &self.manifest_bytes }
    pub fn into_execution(self, host: &EngineDescriptor) -> Result<LoadedRelease, ReleaseError> {
        self.manifest.core.engine_requirement.check(host)?;
        Ok(LoadedRelease(self))
    }
    // Archival copies use the retained verified bytes so a replaced source file
    // cannot change what a completed inspection later saves beside a run.
    pub fn write_to(&self, destination: &Path) -> Result<(), ReleaseError> {
        fs::create_dir(destination).map_err(|error| crate::error::io(destination, error))?;
        for role in PayloadRole::ALL { write_new(&destination.join(role.filename()), self.payload_bytes(role))?; }
        write_new(&destination.join("release.json"), &self.manifest_bytes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DecodeUsage { pub container_items: u64, pub string_bytes: u64 }

#[derive(Clone)]
pub struct LoadedRelease(InspectedRelease);
impl LoadedRelease {
    pub fn from_packs(packs: LoadedPacks, build_inputs: BuildInputs, effective_calibration: EffectiveCalibration, engine: EngineDescriptor) -> Result<Self, ReleaseError> {
        engine.check(&EngineDescriptor::current())?;
        validate_metadata(&build_inputs, &effective_calibration, &engine, &packs)?;
        let mut payloads: BTreeMap<PayloadRole, Arc<[u8]>> = BTreeMap::new();
        payloads.insert(PayloadRole::BuildInputs, canonical_json(&build_inputs)?.into());
        payloads.insert(PayloadRole::EffectiveCalibration, canonical_json(&effective_calibration)?.into());
        for (role, bytes) in [(PayloadRole::World, packs.content.to_bytes()), (PayloadRole::Battle, packs.battle.to_bytes()), (PayloadRole::Narration, packs.narration.to_bytes()), (PayloadRole::Story, packs.story.to_bytes()), (PayloadRole::Codex, packs.codex.to_bytes()), (PayloadRole::Telling, packs.telling.to_bytes())] { payloads.insert(role, bytes.into()); }
        let entries = PayloadRole::ALL.into_iter().map(|role| PayloadEntry { role, path: role.filename().into(), length_decimal: payloads[&role].len().to_string(), blake3: Digest::of(&payloads[&role]), format_version: role.format_version() }).collect();
        let manifest = ReleaseManifest::new(ReleaseCore { engine_requirement: engine, origin: ReleaseOrigin { class: OriginClass::Authored, recipe_digest: build_inputs.identity()? }, entries })?;
        let manifest_bytes: Arc<[u8]> = canonical_json(&manifest)?.into();
        if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES { return Err(ReleaseError::InputLimitExceeded { role: None, limit: MAX_MANIFEST_BYTES }); }
        drop(packs);
        let (packs, decode_usage) = decode_packs(&payloads)?;
        Ok(Self(InspectedRelease { manifest, build_inputs, effective_calibration, decode_usage, packs, payloads, manifest_bytes }))
    }
    pub fn manifest(&self) -> &ReleaseManifest { self.0.manifest() }
    pub fn manifest_digest(&self) -> Digest { self.0.manifest_digest() }
    pub fn id(&self) -> Digest { self.0.id() }
    pub fn packs(&self) -> &LoadedPacks { self.0.packs() }
    pub fn build_inputs(&self) -> &BuildInputs { self.0.build_inputs() }
    pub fn effective_calibration(&self) -> &EffectiveCalibration { self.0.effective_calibration() }
    pub fn decode_usage(&self) -> DecodeUsage { self.0.decode_usage() }
    pub fn payload_bytes(&self, role: PayloadRole) -> &[u8] { self.0.payload_bytes(role) }
    pub fn manifest_bytes(&self) -> &[u8] { self.0.manifest_bytes() }
    pub fn write_to(&self, destination: &Path) -> Result<(), ReleaseError> { self.0.write_to(destination) }
    pub fn into_inspected(self) -> InspectedRelease { self.0 }
}

fn validate_metadata(inputs: &BuildInputs, calibration: &EffectiveCalibration, engine: &EngineDescriptor, packs: &LoadedPacks) -> Result<(), ReleaseError> {
    inputs.validate()?; calibration.validate()?;
    if inputs.producer.semantics_source_id != engine.semantics_source_id || inputs.calibration_digest != calibration.calibration_digest {
        return Err(ReleaseError::InvalidManifest { message: "recipe engine/calibration identity disagrees with the release".into() });
    }
    if calibration.world_fingerprint != Digest::from(packs.content.fingerprint()) || calibration.battle_fingerprint != Digest::from(packs.battle.fingerprint()) || calibration.players != packs.content.population.count || calibration.floors != packs.content.floors.iter().map(|floor| floor.number).collect::<Vec<_>>() {
        return Err(ReleaseError::InvalidManifest { message: "effective report disagrees with its authoritative packs".into() });
    }
    if inputs.players.is_some_and(|players| players!=calibration.players) || inputs.floors.is_some_and(|floor| calibration.floors.last()!=Some(&floor)) {
        return Err(ReleaseError::InvalidManifest { message: "declared population/floor selection disagrees with its authoritative packs".into() });
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), ReleaseError> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path).map_err(|error| crate::error::io(path, error))?;
    file.write_all(bytes).map_err(|error| crate::error::io(path, error))?;
    file.sync_all().map_err(|error| crate::error::io(path, error))
}

pub fn load(root: &Path, host: &EngineDescriptor) -> Result<LoadedRelease, ReleaseError> { inspect(root)?.into_execution(host) }

pub fn inspect(root: &Path) -> Result<InspectedRelease, ReleaseError> {
    let metadata = fs::symlink_metadata(root).map_err(|error| crate::error::io(root, error))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() { return Err(ReleaseError::UnsafePath { path: root.display().to_string() }); }
    let manifest_bytes: Arc<[u8]> = read_bounded(&root.join("release.json"), MAX_MANIFEST_BYTES, None)?.into();
    let manifest: ReleaseManifest = crate::strict_json(&manifest_bytes, "release.json")?;
    manifest.validate()?;
    check_roster(root)?;
    let mut payloads = BTreeMap::new();
    for entry in &manifest.core.entries { payloads.insert(entry.role, Arc::<[u8]>::from(read_payload(root, entry)?)); }
    let build_inputs: BuildInputs = crate::strict_json(&payloads[&PayloadRole::BuildInputs], PayloadRole::BuildInputs.filename())?;
    let effective_calibration: EffectiveCalibration = crate::strict_json(&payloads[&PayloadRole::EffectiveCalibration], PayloadRole::EffectiveCalibration.filename())?;
    if build_inputs.identity()? != manifest.core.origin.recipe_digest { return Err(ReleaseError::InvalidManifest { message: "recipe digest differs from manifest origin".into() }); }
    let (packs, decode_usage) = decode_packs(&payloads)?;
    validate_metadata(&build_inputs, &effective_calibration, &manifest.core.engine_requirement, &packs)?;
    Ok(InspectedRelease { manifest, build_inputs, effective_calibration, decode_usage, packs, payloads, manifest_bytes })
}

pub(crate) fn check_roster(root: &Path) -> Result<(), ReleaseError> {
    let expected: BTreeSet<_> = std::iter::once("release.json").chain(PayloadRole::ALL.into_iter().map(PayloadRole::filename)).collect();
    let mut seen = BTreeSet::new();
    for entry in fs::read_dir(root).map_err(|error| crate::error::io(root, error))? {
        let entry = entry.map_err(|error| crate::error::io(root, error))?;
        let name = entry.file_name().into_string().map_err(|_| ReleaseError::UnsafePath { path: "non-UTF-8 artifact entry".into() })?;
        if !expected.contains(name.as_str()) { return Err(ReleaseError::UnexpectedPayload { path: name }); }
        let kind = entry.file_type().map_err(|error| crate::error::io(&entry.path(), error))?;
        if !kind.is_file() { return Err(ReleaseError::UnsafePath { path: name }); }
        seen.insert(name);
    }
    for role in PayloadRole::ALL { if !seen.contains(role.filename()) { return Err(ReleaseError::MissingPayload { role }); } }
    if !seen.contains("release.json") { return Err(ReleaseError::InvalidManifest { message: "missing release.json".into() }); }
    Ok(())
}

pub(crate) fn read_payload(root: &Path, entry: &PayloadEntry) -> Result<Vec<u8>, ReleaseError> {
    if entry.path != entry.role.filename() { return Err(ReleaseError::UnsafePath { path: entry.path.clone() }); }
    let expected = entry.length()?;
    let limit = crate::payload_limit(entry.role);
    if expected > limit { return Err(ReleaseError::InputLimitExceeded { role: Some(entry.role), limit }); }
    let bytes = read_bounded(&root.join(&entry.path), expected, Some(entry.role))?;
    let observed = bytes.len() as u64;
    if observed != expected { return Err(ReleaseError::LengthMismatch { role: entry.role, expected, observed }); }
    let observed = Digest::of(&bytes);
    if observed != entry.blake3 { return Err(ReleaseError::DigestMismatch { role: entry.role, expected: entry.blake3, observed }); }
    Ok(bytes)
}

fn read_bounded(path: &Path, limit: u64, role: Option<PayloadRole>) -> Result<Vec<u8>, ReleaseError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| if error.kind()==std::io::ErrorKind::NotFound { match role { Some(role) => ReleaseError::MissingPayload { role }, None => crate::error::io(path, error) } } else { crate::error::io(path, error) })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() { return Err(ReleaseError::UnsafePath { path: path.display().to_string() }); }
    let mut options = OpenOptions::new(); options.read(true);
    #[cfg(target_os="linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Linux O_NOFOLLOW prevents the final component becoming a symlink
        // between metadata inspection and opening the payload.
        const O_NOFOLLOW: i32 = 0x20000;
        options.custom_flags(O_NOFOLLOW);
    }
    let file: File = options.open(path).map_err(|error| crate::error::io(path, error))?;
    let actual = file.metadata().map_err(|error| crate::error::io(path, error))?;
    if !actual.is_file() { return Err(ReleaseError::UnsafePath { path: path.display().to_string() }); }
    let observed = actual.len();
    if observed > limit {
        return match role { Some(role) => Err(ReleaseError::LengthMismatch { role, expected: limit, observed }), None => Err(ReleaseError::InputLimitExceeded { role, limit }) };
    }
    let mut bytes = Vec::new();
    file.take(limit.checked_add(1).expect("documented release byte limit fits")).read_to_end(&mut bytes).map_err(|error| crate::error::io(path, error))?;
    if bytes.len() as u64 > limit {
        return match role { Some(role) => Err(ReleaseError::LengthMismatch { role, expected: limit, observed: bytes.len() as u64 }), None => Err(ReleaseError::InputLimitExceeded { role, limit }) };
    }
    Ok(bytes)
}

fn decode_packs(payloads: &BTreeMap<PayloadRole, Arc<[u8]>>) -> Result<(LoadedPacks, DecodeUsage), ReleaseError> {
    let mut budget = DecodeBudget::new(DECODE_LIMITS);
    macro_rules! decode {
        ($role:expr, $type:path, $error:path) => {{
            let role = $role;
            let bytes = &payloads[&role];
            if let Some(format) = bytes.get(4..8) {
                let observed = u32::from_le_bytes(format.try_into().expect("four-byte pack format"));
                if observed != role.format_version() { return Err(ReleaseError::UnsupportedPackFormat { role, expected: role.format_version(), observed }); }
            }
            <$type>::from_bytes_bounded(bytes, &mut budget).map_err(|error| {
                use $error as PackError;
                match error {
                    PackError::Limit(failure) => ReleaseError::DecodeLimitExceeded { role, failure },
                    PackError::TrailingBytes { remaining } => ReleaseError::TrailingPackData { role, remaining },
                    PackError::Format { found, expected } => ReleaseError::UnsupportedPackFormat { role, expected, observed: found },
                    other => ReleaseError::PackDecode { role, message: other.to_string() },
                }
            })?
        }};
    }
    let content = Content::from_bytes_bounded(&payloads[&PayloadRole::World], &mut budget).map_err(|error| {
        let role = PayloadRole::World;
        match error {
            a2_content::LoadError::Limit(failure) => ReleaseError::DecodeLimitExceeded { role, failure },
            a2_content::LoadError::TrailingBytes { remaining } => ReleaseError::TrailingPackData { role, remaining },
            a2_content::LoadError::Format { found, expected } => ReleaseError::UnsupportedPackFormat { role, expected, observed: found },
            a2_content::LoadError::Runtime(message) => ReleaseError::InvalidRuntimeContent { role: Some(role), message },
            other => ReleaseError::PackDecode { role, message: other.to_string() },
        }
    })?;
    let battle = decode!(PayloadRole::Battle, BattlePack, a2_battle::pack::LoadError);
    let narration = decode!(PayloadRole::Narration, NarrationPack, a2_battle::pack::LoadError);
    let story = decode!(PayloadRole::Story, StoryPack, a2_story::StoryLoadError);
    let codex = decode!(PayloadRole::Codex, CodexPack, a2_content::codex::CodexLoadError);
    let telling = decode!(PayloadRole::Telling, TellingPack, a2_content::telling::TellingLoadError);
    let usage = DecodeUsage { container_items: budget.total_items() as u64, string_bytes: budget.string_bytes() as u64 };
    Ok((LoadedPacks::new(content, battle, narration, story, codex, telling)?, usage))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partial_payloads() -> BTreeMap<PayloadRole, Arc<[u8]>> {
        let content = Content::empty("partial-release"); let battle = BattlePack::default();
        let narration = NarrationPack::default();
        let story = StoryPack { world_fingerprint: content.fingerprint(), definition: Default::default() };
        let codex = CodexPack { world_fingerprint: content.fingerprint(), lore: Default::default() };
        let telling = TellingPack { world_fingerprint: content.fingerprint(), words: Default::default() };
        [(PayloadRole::World, content.to_bytes()), (PayloadRole::Battle, battle.to_bytes()), (PayloadRole::Narration, narration.to_bytes()), (PayloadRole::Story, story.to_bytes()), (PayloadRole::Codex, codex.to_bytes()), (PayloadRole::Telling, telling.to_bytes())].into_iter().map(|(role, bytes)| (role, bytes.into())).collect()
    }

    #[test]
    fn every_pack_role_rejects_trailing_data_before_runtime_construction() {
        for role in PayloadRole::ALL.into_iter().skip(2) {
            let mut payloads = partial_payloads(); let mut bytes = payloads[&role].to_vec(); bytes.push(0);
            payloads.insert(role, bytes.into());
            assert!(matches!(decode_packs(&payloads), Err(ReleaseError::TrailingPackData { role: rejected, remaining: 1 }) if rejected==role), "{role:?}");
        }
    }

    #[test]
    fn every_pack_role_rejects_unknown_format_and_truncated_body() {
        for role in PayloadRole::ALL.into_iter().skip(2) {
            let mut payloads = partial_payloads(); let mut bytes = payloads[&role].to_vec();
            bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes()); payloads.insert(role, bytes.into());
            assert!(matches!(decode_packs(&payloads), Err(ReleaseError::UnsupportedPackFormat { role: rejected, .. }) if rejected==role), "{role:?}");
            let mut payloads = partial_payloads(); let mut bytes = payloads[&role].to_vec(); bytes.truncate(8); payloads.insert(role, bytes.into());
            assert!(matches!(decode_packs(&payloads), Err(ReleaseError::PackDecode { role: rejected, .. }) if rejected==role), "{role:?}");
        }
    }

    #[test]
    fn partial_wire_packs_cannot_become_a_runtime_release() {
        assert!(matches!(decode_packs(&partial_payloads()), Err(ReleaseError::InvalidRuntimeContent { .. })));
    }
}
