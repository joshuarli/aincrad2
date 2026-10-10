use serde::{Deserialize, Deserializer, Serialize, Serializer};
use crate::ReleaseError;

pub const RELEASE_FORMAT: u32 = 1;
pub const BUILD_INPUTS_FORMAT: u32 = 1;
pub const EFFECTIVE_CALIBRATION_FORMAT: u32 = 2;
pub const DEVELOPMENT_VARIANT_FORMAT: u32 = 1;
pub const ENGINE_CONTRACT_VERSION: u32 = 1;
pub const TIME_CONTRACT: &str = "checked-u32-minutes-subminute-millis-v2";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Digest([u8; 32]);
impl Digest {
    pub fn of(bytes: &[u8]) -> Self { Self(*blake3::hash(bytes).as_bytes()) }
    pub fn bytes(&self) -> &[u8; 32] { &self.0 }
    pub fn hex(&self) -> String { hex(&self.0) }
    pub fn parse(value: &str) -> Result<Self, String> {
        if value.len() != 64 { return Err("a digest must have 64 lowercase hexadecimal characters".into()); }
        let mut bytes = [0; 32];
        for (output, pair) in bytes.iter_mut().zip(value.as_bytes().chunks_exact(2)) {
            let nibble = |byte: u8| match byte { b'0'..=b'9' => Some(byte-b'0'), b'a'..=b'f' => Some(byte-b'a'+10), _ => None };
            *output = nibble(pair[0]).ok_or("invalid digest hexadecimal")? * 16 + nibble(pair[1]).ok_or("invalid digest hexadecimal")?;
        }
        Ok(Self(bytes))
    }
}
impl From<[u8; 32]> for Digest { fn from(bytes: [u8; 32]) -> Self { Self(bytes) } }
impl core::fmt::Display for Digest { fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str(&self.hex()) } }
impl Serialize for Digest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serializer.serialize_str(&self.hex()) }
}
impl<'de> Deserialize<'de> for Digest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len()*2);
    for byte in bytes { result.push(DIGITS[usize::from(byte >> 4)] as char); result.push(DIGITS[usize::from(byte & 15)] as char); }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PayloadRole { BuildInputs, EffectiveCalibration, World, Battle, Narration, Story, Codex, Telling }
impl PayloadRole {
    pub const ALL: [Self; 8] = [Self::BuildInputs, Self::EffectiveCalibration, Self::World, Self::Battle, Self::Narration, Self::Story, Self::Codex, Self::Telling];
    pub fn filename(self) -> &'static str {
        match self { Self::BuildInputs => "build-inputs.json", Self::EffectiveCalibration => "effective-calibration.json", Self::World => "content.pack", Self::Battle => "battle.pack", Self::Narration => "battle-text.pack", Self::Story => "story.pack", Self::Codex => "codex.pack", Self::Telling => "telling.pack" }
    }
    pub fn format_version(self) -> u32 {
        match self { Self::BuildInputs => BUILD_INPUTS_FORMAT, Self::EffectiveCalibration => EFFECTIVE_CALIBRATION_FORMAT, Self::World => a2_content::PACK_FORMAT, Self::Battle => a2_battle::pack::BATTLE_PACK_FORMAT, Self::Narration => a2_battle_text::pack::NARRATION_FORMAT, Self::Story => a2_story::STORY_FORMAT, Self::Codex => a2_content::codex::CODEX_FORMAT, Self::Telling => a2_content::telling::TELLING_FORMAT }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineDescriptor {
    pub engine_contract_version: u32,
    pub semantics_source_id: Digest,
    pub required_causal_features: Vec<String>,
    pub supported_time_contract: String,
}
impl EngineDescriptor {
    pub fn current() -> Self {
        Self { engine_contract_version: ENGINE_CONTRACT_VERSION, semantics_source_id: Digest::parse(env!("A2_SEMANTICS_SOURCE_ID")).expect("build emits canonical digest"), required_causal_features: Vec::new(), supported_time_contract: TIME_CONTRACT.into() }
    }
    pub fn check(&self, host: &Self) -> Result<(), ReleaseError> {
        if self != host { return Err(ReleaseError::EngineMismatch { expected: self.clone(), observed: host.clone() }); }
        Ok(())
    }
    pub(crate) fn validate(&self) -> Result<(), ReleaseError> {
        if self.engine_contract_version != ENGINE_CONTRACT_VERSION || self.supported_time_contract != TIME_CONTRACT {
            return Err(ReleaseError::InvalidManifest { message: "unsupported engine or time contract".into() });
        }
        if self.required_causal_features.windows(2).any(|pair| pair[0] >= pair[1]) || self.required_causal_features.iter().any(String::is_empty) {
            return Err(ReleaseError::InvalidManifest { message: "causal features must be sorted, unique and nonempty".into() });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadEntry { pub role: PayloadRole, pub path: String, pub length_decimal: String, pub blake3: Digest, pub format_version: u32 }
impl PayloadEntry {
    pub fn length(&self) -> Result<u64, ReleaseError> {
        let value = &self.length_decimal;
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) || (value.len()>1 && value.starts_with('0')) {
            return Err(ReleaseError::InvalidManifest { message: format!("{} length is not canonical decimal", self.role.filename()) });
        }
        value.parse().map_err(|_| ReleaseError::InvalidManifest { message: format!("{} length exceeds u64", self.role.filename()) })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OriginClass { Authored }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseOrigin { pub class: OriginClass, pub recipe_digest: Digest }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseCore { pub engine_requirement: EngineDescriptor, pub origin: ReleaseOrigin, pub entries: Vec<PayloadEntry> }
impl ReleaseCore {
    pub fn identity(&self) -> Result<Digest, ReleaseError> {
        self.validate()?;
        let bytes = crate::canonical_json(self)?;
        let mut hasher = blake3::Hasher::new(); hasher.update(b"aincrad2-release-core-v1\0"); hasher.update(&bytes);
        Ok(Digest::from(*hasher.finalize().as_bytes()))
    }
    pub fn validate(&self) -> Result<(), ReleaseError> {
        self.engine_requirement.validate()?;
        let mut seen = std::collections::BTreeSet::new();
        let mut total = 0u64;
        for entry in &self.entries {
            if !seen.insert(entry.role) { return Err(ReleaseError::DuplicateRole { role: entry.role }); }
            if entry.path != entry.role.filename() { return Err(ReleaseError::UnsafePath { path: entry.path.clone() }); }
            if entry.format_version != entry.role.format_version() { return Err(ReleaseError::UnsupportedPackFormat { role: entry.role, expected: entry.role.format_version(), observed: entry.format_version }); }
            let length = entry.length()?;
            if length > crate::payload_limit(entry.role) { return Err(ReleaseError::InputLimitExceeded { role: Some(entry.role), limit: crate::payload_limit(entry.role) }); }
            total = total.checked_add(length).ok_or(ReleaseError::InputLimitExceeded { role: None, limit: crate::MAX_TOTAL_PAYLOAD_BYTES })?;
        }
        if total > crate::MAX_TOTAL_PAYLOAD_BYTES { return Err(ReleaseError::InputLimitExceeded { role: None, limit: crate::MAX_TOTAL_PAYLOAD_BYTES }); }
        for role in PayloadRole::ALL { if !seen.contains(&role) { return Err(ReleaseError::MissingPayload { role }); } }
        if self.entries.iter().map(|entry| entry.role).ne(PayloadRole::ALL) { return Err(ReleaseError::InvalidManifest { message: "payload entries are not in canonical role order".into() }); }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseManifest { pub release_format: u32, pub release_id: Digest, pub core: ReleaseCore }
impl ReleaseManifest {
    pub fn new(core: ReleaseCore) -> Result<Self, ReleaseError> { Ok(Self { release_format: RELEASE_FORMAT, release_id: core.identity()?, core }) }
    pub fn validate(&self) -> Result<(), ReleaseError> {
        if self.release_format != RELEASE_FORMAT { return Err(ReleaseError::UnsupportedReleaseFormat { observed: self.release_format }); }
        let observed = self.core.identity()?;
        if self.release_id != observed { return Err(ReleaseError::ReleaseIdentityMismatch { expected: self.release_id, observed }); }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceInput { pub path: String, pub blake3: Digest }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceGroup { pub name: String, pub sources: Vec<SourceInput> }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Subsystem { Eating, Leisure, Medicine, Shelf, Styles, Cast, Gossip }
impl Subsystem {
    pub const ALL: [Self; 7] = [Self::Eating, Self::Leisure, Self::Medicine, Self::Shelf, Self::Styles, Self::Cast, Self::Gossip];
    pub fn name(self) -> &'static str {
        match self { Self::Eating => "eating", Self::Leisure => "leisure", Self::Medicine => "medicine", Self::Shelf => "shelf", Self::Styles => "styles", Self::Cast => "cast", Self::Gossip => "gossip" }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericOverride { pub canonical_selector: String, pub value_decimal: String }
impl NumericOverride {
    fn validate(&self) -> Result<(), ReleaseError> {
        let invalid = |message: &str| ReleaseError::InvalidManifest { message: message.into() };
        let value = self.value_decimal.parse::<i64>().map_err(|_| invalid("development numeric value must fit signed i64"))?;
        if self.value_decimal != value.to_string() { return Err(invalid("development numeric value must be canonical signed decimal")); }
        let selector = &self.canonical_selector;
        if selector.is_empty() || selector.len() as u64 > crate::MAX_JSON_PAYLOAD_BYTES || selector.chars().any(char::is_control) { return Err(invalid("development numeric selector must be bounded and nonempty")); }
        let Some(terminal) = selector.strip_suffix(']') else { return Err(invalid("development numeric selector must end in an argument or property slot")); };
        let argument = terminal.rsplit_once(".arg[").is_some_and(|(prefix, index)| !prefix.is_empty() && index.parse::<u32>().is_ok_and(|value| index==value.to_string()));
        let property = terminal.rsplit_once(".prop[").is_some_and(|(prefix, name)| !prefix.is_empty() && !name.is_empty() && !name.chars().any(|character| character=='[' || character==']' || character.is_whitespace()));
        if !argument && !property { return Err(invalid("development numeric selector has no canonical argument or property slot")); }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentVariant { pub format: u32, pub baseline_world_overlays: Vec<SourceGroup>, pub numeric_override: Option<NumericOverride>, pub disabled_subsystems: Vec<Subsystem> }
impl DevelopmentVariant {
    fn validate(&self) -> Result<(), ReleaseError> {
        if self.format != DEVELOPMENT_VARIANT_FORMAT { return Err(ReleaseError::UnsupportedDevelopmentVariantFormat { observed: self.format }); }
        if let Some(number) = &self.numeric_override { number.validate()?; }
        let mut seen = Vec::new();
        for &system in &self.disabled_subsystems { if seen.contains(&system) { return Err(ReleaseError::InvalidManifest { message: format!("duplicate disabled subsystem {}", system.name()) }); } seen.push(system); }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProducerIdentity { pub semantics_source_id: Digest, pub producer_source_id: Digest, pub source_commit: Option<String>, pub dirty: bool, pub toolchain: String }
pub fn current_producer() -> ProducerIdentity {
    let commit = env!("A2_SOURCE_COMMIT");
    ProducerIdentity { semantics_source_id: EngineDescriptor::current().semantics_source_id, producer_source_id: Digest::parse(env!("A2_PRODUCER_SOURCE_ID")).expect("build emits canonical producer digest"), source_commit: (!commit.is_empty()).then(|| commit.into()), dirty: env!("A2_SOURCE_DIRTY") == "true", toolchain: env!("A2_BUILD_TOOLCHAIN").into() }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildInputs { pub format: u32, pub sources: Vec<SourceInput>, pub overlays: Vec<SourceGroup>, pub calibration_digest: Digest, pub players: Option<u16>, pub floors: Option<u8>, pub development_variant: Option<DevelopmentVariant>, pub producer: ProducerIdentity }
impl BuildInputs {
    pub fn identity(&self) -> Result<Digest, ReleaseError> { self.validate()?; Ok(Digest::of(&crate::canonical_json(self)?)) }
    pub(crate) fn validate(&self) -> Result<(), ReleaseError> {
        if self.format != BUILD_INPUTS_FORMAT { return Err(ReleaseError::UnsupportedPackFormat { role: PayloadRole::BuildInputs, expected: BUILD_INPUTS_FORMAT, observed: self.format }); }
        fn sources(values: &[SourceInput]) -> Result<(), ReleaseError> {
            if values.windows(2).any(|pair| pair[0].path >= pair[1].path) { return Err(ReleaseError::InvalidManifest { message: "logical source paths must be sorted and unique".into() }); }
            for value in values {
                let path = std::path::Path::new(&value.path);
                if value.path.is_empty() || value.path.contains('\\') || path.components().any(|part| !matches!(part, std::path::Component::Normal(_))) { return Err(ReleaseError::UnsafePath { path: value.path.clone() }); }
            }
            Ok(())
        }
        sources(&self.sources)?;
        for overlay in &self.overlays { if overlay.name.is_empty() { return Err(ReleaseError::InvalidManifest { message: "overlay logical name is empty".into() }); } sources(&overlay.sources)?; }
        if self.players == Some(0) || self.floors == Some(0) { return Err(ReleaseError::InvalidManifest { message: "explicit population/floors must be positive".into() }); }
        if let Some(variant) = &self.development_variant {
            variant.validate()?;
            for overlay in &variant.baseline_world_overlays {
                if overlay.name.is_empty() { return Err(ReleaseError::InvalidManifest { message: "baseline overlay logical name is empty".into() }); }
                sources(&overlay.sources)?;
            }
        }
        Ok(())
    }
}

fn framed_profile_digest(canonical:&[u8]) -> Digest {
    let mut bytes=b"a2-calibration-profile-v1\0".to_vec();
    bytes.extend_from_slice(&u64::try_from(canonical.len()).expect("bounded profile length fits").to_le_bytes());
    bytes.extend_from_slice(canonical);Digest::of(&bytes)
}
/// Complete profiles and retained candidate proposals share one profile identity
/// domain so a valid exported candidate has the same identity when compiled.
pub fn calibration_profile_digest(profile:&a2_base::calibration::profile::CalibrationProfile) -> Result<Digest,ReleaseError> {
    Ok(framed_profile_digest(&crate::canonical_json(profile)?))
}
pub fn calibration_proposal_digest(profile:&serde_json::Value) -> Result<Digest,ReleaseError> {
    Ok(framed_profile_digest(&crate::canonical_json(profile)?))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectiveCalibration {
    pub format: u32,
    pub calibration_digest: Digest,
    pub calibration_identity_hex: String,
    pub calibration_description: String,
    pub profile: a2_base::calibration::profile::CalibrationProfile,
    pub profile_digest: Digest,
    pub world_fingerprint: Digest,
    pub battle_fingerprint: Digest,
    pub players: u16,
    pub floors: Vec<u8>,
}
impl EffectiveCalibration {
    pub fn new(calibration: &a2_base::calibration::Calibration, packs: &crate::LoadedPacks) -> Self {
        let bytes = calibration.identity_bytes();
        let profile=a2_base::calibration::profile::CalibrationProfile {format:a2_base::calibration::profile::CalibrationProfile::FORMAT,parent_digest:None,controls:calibration.into()};
        let profile_digest=calibration_profile_digest(&profile).expect("complete integer profile is canonical JSON");
        Self { format: EFFECTIVE_CALIBRATION_FORMAT, profile, profile_digest, calibration_digest: Digest::of(&bytes), calibration_identity_hex: hex(&bytes), calibration_description: format!("{calibration:#?}"), world_fingerprint: Digest::from(packs.content().fingerprint()), battle_fingerprint: Digest::from(packs.battle().fingerprint()), players: packs.content().population.count, floors: packs.content().floors.iter().map(|floor| floor.number).collect() }
    }
    pub(crate) fn validate(&self) -> Result<(), ReleaseError> {
        if self.format != EFFECTIVE_CALIBRATION_FORMAT { return Err(ReleaseError::UnsupportedPackFormat { role: PayloadRole::EffectiveCalibration, expected: EFFECTIVE_CALIBRATION_FORMAT, observed: self.format }); }
        if self.calibration_description.trim().is_empty() { return Err(ReleaseError::InvalidManifest { message: "calibration description is empty".into() }); }
        if self.calibration_description.len() as u64 > crate::MAX_JSON_PAYLOAD_BYTES { return Err(ReleaseError::InputLimitExceeded { role: Some(PayloadRole::EffectiveCalibration), limit: crate::MAX_JSON_PAYLOAD_BYTES }); }
        if self.profile.format!=a2_base::calibration::profile::CalibrationProfile::FORMAT || self.profile.parent_digest.as_ref().is_some_and(|digest|digest.len()!=64||!digest.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte))) { return Err(ReleaseError::InvalidManifest {message:"invalid complete calibration profile envelope".into()}); }
        if calibration_profile_digest(&self.profile)?!=self.profile_digest || Digest::of(&self.profile.borrowed().identity_bytes())!=self.calibration_digest { return Err(ReleaseError::InvalidManifest {message:"complete calibration profile disagrees with its identities".into()}); }
        let text = self.calibration_identity_hex.as_bytes();
        if text.len()%2 != 0 || text.is_empty() || !text.iter().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)) { return Err(ReleaseError::InvalidManifest { message: "calibration identity is not canonical hex".into() }); }
        let nibble = |byte:u8| if byte <= b'9' { byte-b'0' } else { byte-b'a'+10 };
        let bytes: Vec<u8> = text.chunks_exact(2).map(|pair| nibble(pair[0])*16+nibble(pair[1])).collect();
        if Digest::of(&bytes) != self.calibration_digest { return Err(ReleaseError::InvalidManifest { message: "calibration identity digest mismatch".into() }); }
        if self.floors.windows(2).any(|pair| pair[0] >= pair[1]) { return Err(ReleaseError::InvalidManifest { message: "effective floors must be sorted and unique".into() }); }
        Ok(())
    }
}
