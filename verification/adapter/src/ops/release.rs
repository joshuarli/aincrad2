//! The `release` domain over production: `a2_release::inspect` on a release directory.
//!
//! `init` names a directory by a path under the evidence root (never inline bytes), calls
//! the production loader and projects what production decoded. Refusals carry the loader's
//! failure class as a token. `execute`, `archive`, `drift` and `relocate` exercise
//! `into_execution`, `write_to` and the retained bytes. The Lean oracle reads the same
//! directory with its own reader; neither side sees the other's answer.
//!
//! A state received over the wire (`load`) is only a projection: it is validated and
//! stepped by the adapter's own rules over the projection, because production cannot
//! rebuild a release from a projection.

use std::path::{Path, PathBuf};

use a2_release::{Digest, EngineDescriptor, InspectedRelease, PayloadRole, ReleaseError, inspect};

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact};

pub struct ReleaseDomain;

pub static DOMAIN: ReleaseDomain = ReleaseDomain;

const PARAMS_SCHEMA: &str = "release.params/1";
const STATE_SCHEMA: &str = "release/1";

/// Facts the verdict of the reader does not cover; the same list on both sides.
const UNMODELED: [&str; 4] =
    ["calibration.identity-bytes", "calibration.players-floors", "packs.body", "profile.controls"];

/// How one extracted release field reaches the adapter's transition state. This is
/// separate from `Driver::fields`: the held state has only a path and a decoded release,
/// while the extraction reader consumes nested fields before producing this summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExtractionProjection {
    Exact { path: &'static str },
    Summary { path: &'static str, reason: &'static str },
    NotExported { reason: &'static str },
}

/// The state projection is intentionally smaller than the independent reader's decoded
/// value. Keep every modeled extraction field classified here so coverage cannot mistake
/// a count or digest summary for the underlying value.
pub(crate) fn extraction_projection(field: &str) -> Option<ExtractionProjection> {
    use ExtractionProjection as P;
    Some(match field {
        "BuildInputs.calibration_digest" => P::Exact { path: "build_inputs.calibration_digest" },
        "BuildInputs.development_variant" => P::Summary {
            path: "build_inputs.development_variant",
            reason: "only presence is exported; variant contents are not carried",
        },
        "BuildInputs.floors" => P::Exact { path: "build_inputs.floors" },
        "BuildInputs.format" => P::Exact { path: "build_inputs.format" },
        "BuildInputs.overlays" => P::Summary {
            path: "build_inputs.overlay_count,build_inputs.overlay_source_count",
            reason: "counts do not preserve overlay names, paths or digests",
        },
        "BuildInputs.players" => P::Exact { path: "build_inputs.players" },
        "BuildInputs.producer" => P::Summary {
            path: "build_inputs.producer",
            reason: "raw source commit and toolchain are replaced by digests",
        },
        "BuildInputs.sources" => P::Summary {
            path: "build_inputs.source_count",
            reason: "the source count does not preserve source paths or digests",
        },
        "CalibrationProfile.format" => P::Exact { path: "calibration.profile_format" },
        "CalibrationProfile.parent_digest" => P::Exact { path: "calibration.profile_parent_digest" },
        "CodexPack.world_fingerprint" => P::Exact { path: "packs[codex].header_fingerprint" },
        "DevelopmentVariant.baseline_world_overlays" => P::NotExported {
            reason: "development variant contents are reduced to a presence flag",
        },
        "DevelopmentVariant.disabled_subsystems" => P::NotExported {
            reason: "development variant contents are reduced to a presence flag",
        },
        "DevelopmentVariant.format" => P::NotExported {
            reason: "development variant contents are reduced to a presence flag",
        },
        "DevelopmentVariant.numeric_override" => P::NotExported {
            reason: "development variant contents are reduced to a presence flag",
        },
        "EdgeDef.from" => P::Summary {
            path: "packs[world].extra.edge_endpoints_blake3",
            reason: "endpoint pairs are hashed; individual endpoints are not carried",
        },
        "EdgeDef.id" => P::Summary {
            path: "packs[world].extra.edge_count",
            reason: "the count does not preserve edge identifiers",
        },
        "EdgeDef.to" => P::Summary {
            path: "packs[world].extra.edge_endpoints_blake3",
            reason: "endpoint pairs are hashed; individual endpoints are not carried",
        },
        "EffectiveCalibration.battle_fingerprint" => P::Exact { path: "calibration.battle_fingerprint" },
        "EffectiveCalibration.calibration_description" => P::Summary {
            path: "calibration.description_bytes",
            reason: "only the byte length is exported",
        },
        "EffectiveCalibration.calibration_digest" => P::Exact { path: "calibration.calibration_digest" },
        "EffectiveCalibration.calibration_identity_hex" => P::Summary {
            path: "calibration.identity_bytes",
            reason: "only the decoded byte length is exported",
        },
        "EffectiveCalibration.floors" => P::Exact { path: "calibration.floors" },
        "EffectiveCalibration.format" => P::Exact { path: "calibration.format" },
        "EffectiveCalibration.players" => P::Exact { path: "calibration.players" },
        "EffectiveCalibration.profile" => P::Summary {
            path: "calibration.profile_format,calibration.profile_parent_digest",
            reason: "profile controls are not carried",
        },
        "EffectiveCalibration.profile_digest" => P::Exact { path: "calibration.profile_digest" },
        "EffectiveCalibration.world_fingerprint" => P::Exact { path: "calibration.world_fingerprint" },
        "EngineDescriptor.engine_contract_version" => P::Exact { path: "manifest.engine.contract" },
        "EngineDescriptor.required_causal_features" => P::Summary {
            path: "manifest.engine.required_causal_features",
            reason: "feature names are replaced by their BLAKE3 digests",
        },
        "EngineDescriptor.semantics_source_id" => P::Exact { path: "manifest.engine.semantics_source_id" },
        "EngineDescriptor.supported_time_contract" => P::NotExported {
            reason: "the reader validates the fixed time contract; transition state omits it",
        },
        "LocationDef.encounter_table" => P::NotExported {
            reason: "the body reader decodes this reference but does not decode its table target; the transition projection omits it",
        },
        "LocationDef.id" => P::Summary {
            path: "packs[world].extra.location_count",
            reason: "the count does not preserve location identifiers",
        },
        "LocationDef.level_max" => P::NotExported {
            reason: "the independent body reader uses the range during validation; the transition projection omits it",
        },
        "LocationDef.level_min" => P::NotExported {
            reason: "the independent body reader uses the range during validation; the transition projection omits it",
        },
        "NumericOverride.canonical_selector" => P::NotExported {
            reason: "numeric overrides are not carried beyond the development-variant presence flag",
        },
        "NumericOverride.value_decimal" => P::NotExported {
            reason: "numeric overrides are not carried beyond the development-variant presence flag",
        },
        "PayloadEntry.blake3" => P::Exact { path: "manifest.entries[].blake3" },
        "PayloadEntry.format_version" => P::Exact { path: "manifest.entries[].format_version" },
        "PayloadEntry.length_decimal" => P::Exact { path: "manifest.entries[].length" },
        "PayloadEntry.path" => P::Exact { path: "manifest.entries[].path" },
        "PayloadEntry.role" => P::Exact { path: "manifest.entries[].role" },
        "ProducerIdentity.dirty" => P::Exact { path: "build_inputs.producer.dirty" },
        "ProducerIdentity.producer_source_id" => P::Exact { path: "build_inputs.producer.producer_source_id" },
        "ProducerIdentity.semantics_source_id" => P::Exact { path: "build_inputs.producer.semantics_source_id" },
        "ProducerIdentity.source_commit" => P::Summary {
            path: "build_inputs.producer.source_commit_blake3",
            reason: "the raw source commit is replaced by its BLAKE3 digest",
        },
        "ProducerIdentity.toolchain" => P::Summary {
            path: "build_inputs.producer.toolchain_blake3",
            reason: "the raw toolchain string is replaced by its BLAKE3 digest",
        },
        "ReleaseCore.engine_requirement" => P::Summary {
            path: "manifest.engine",
            reason: "the supported time contract is omitted and causal feature names are hashed",
        },
        "ReleaseCore.entries" => P::Exact { path: "manifest.entries" },
        "ReleaseCore.origin" => P::Exact {
            path: "manifest.origin_class,manifest.recipe_digest",
        },
        "ReleaseManifest.core" => P::Summary {
            path: "manifest.engine,manifest.entries,manifest.origin_class,manifest.recipe_digest",
            reason: "the core is projected by components; engine time is omitted and feature names are hashed",
        },
        "ReleaseManifest.release_format" => P::Exact { path: "manifest.release_format" },
        "ReleaseManifest.release_id" => P::Exact { path: "manifest.release_id" },
        "ReleaseOrigin.class" => P::Exact { path: "manifest.origin_class" },
        "ReleaseOrigin.recipe_digest" => P::Exact { path: "manifest.recipe_digest" },
        "SourceGroup.name" => P::NotExported { reason: "source group names are not carried; only group counts are exported" },
        "SourceGroup.sources" => P::NotExported { reason: "source group paths and digests are not carried; only counts are exported" },
        "SourceInput.blake3" => P::NotExported { reason: "source paths and digests are not carried; only source counts are exported" },
        "SourceInput.path" => P::NotExported { reason: "source paths and digests are not carried; only source counts are exported" },
        "StoryPack.world_fingerprint" => P::Exact { path: "packs[story].header_fingerprint" },
        "TellingPack.world_fingerprint" => P::Exact { path: "packs[telling].header_fingerprint" },
        "pack-frame.magic+format" => P::Exact { path: "packs[].magic,packs[].format" },
        _ => return None,
    })
}

pub struct Held {
    /// The directory the release was read from, as it was named at `init`.
    root: PathBuf,
    release: InspectedRelease,
}

pub enum State {
    Held(Box<Held>),
    Projected(Json),
}

/// The directory of evidence under which releases live.
pub fn evidence_root() -> PathBuf {
    PathBuf::from(std::env::var("A2_EVIDENCE_ROOT").unwrap_or_else(|_| ".work/evidence".to_string()))
}

fn role_token(r: PayloadRole) -> &'static str {
    match r {
        PayloadRole::BuildInputs => "build-inputs",
        PayloadRole::EffectiveCalibration => "effective-calibration",
        PayloadRole::World => "world",
        PayloadRole::Battle => "battle",
        PayloadRole::Narration => "narration",
        PayloadRole::Story => "story",
        PayloadRole::Codex => "codex",
        PayloadRole::Telling => "telling",
    }
}

fn payload_token(name: &str) -> String {
    match name {
        "release.json" => "manifest".to_string(),
        "build-inputs.json" => "build-inputs".to_string(),
        "effective-calibration.json" => "effective-calibration".to_string(),
        other => other.replace('.', "-"),
    }
}

/// The reason token of an `InvalidManifest` message: which of the loader's checks refused.
fn manifest_reason(message: &str) -> &'static str {
    const TABLE: [(&str, &str); 24] = [
        ("unsupported engine or time contract", "engine-contract"),
        ("causal features must be sorted, unique and nonempty", "causal-features"),
        ("payload entries are not in canonical role order", "entry-order"),
        ("missing release.json", "release-json-missing"),
        ("recipe digest differs from manifest origin", "recipe-digest"),
        ("recipe engine/calibration identity disagrees with the release", "recipe-identity"),
        ("effective report disagrees with its authoritative packs", "report-packs"),
        ("declared population/floor selection disagrees with its authoritative packs", "selection"),
        ("calibration description is empty", "description-empty"),
        ("invalid complete calibration profile envelope", "profile-envelope"),
        ("complete calibration profile disagrees with its identities", "profile-identities"),
        ("calibration identity is not canonical hex", "identity-not-hex"),
        ("calibration identity digest mismatch", "identity-digest"),
        ("effective floors must be sorted and unique", "floors-order"),
        ("logical source paths must be sorted and unique", "source-order"),
        ("overlay logical name is empty", "overlay-name"),
        ("explicit population/floors must be positive", "selection-zero"),
        ("baseline overlay logical name is empty", "baseline-overlay-name"),
        ("development numeric value must fit signed i64", "variant-number-range"),
        ("development numeric value must be canonical signed decimal", "variant-number-canonical"),
        ("development numeric selector must be bounded and nonempty", "variant-selector-bounds"),
        ("development numeric selector must end in an argument or property slot", "variant-selector-slot"),
        ("development numeric selector has no canonical argument or property slot", "variant-selector-form"),
        ("canonical release JSON requires exact safe integers", "canonical-integers"),
    ];
    if let Some((_, reason)) = TABLE.iter().find(|(m, _)| *m == message) {
        return reason;
    }
    if message.ends_with("length is not canonical decimal") {
        "length-not-canonical"
    } else if message.ends_with("length exceeds u64") {
        "length-exceeds-u64"
    } else if message.starts_with("duplicate disabled subsystem") {
        "variant-duplicate-subsystem"
    } else {
        "other"
    }
}

/// The wire class of a production refusal. The variant name in kebab case, the role when
/// the variant carries one, the reason for an invalid manifest.
pub fn class_of(e: &ReleaseError) -> String {
    use ReleaseError as E;
    match e {
        E::UnsupportedReleaseFormat { .. } => "unsupported-release-format".to_string(),
        E::UnsupportedDevelopmentVariantFormat { .. } => {
            "unsupported-development-variant-format".to_string()
        }
        E::InvalidManifest { message } => format!("invalid-manifest-{}", manifest_reason(message)),
        E::InvalidJson { payload, .. } => format!("invalid-json-{}", payload_token(payload)),
        E::DuplicateField { payload, .. } => format!("duplicate-field-{}", payload_token(payload)),
        E::DuplicateRole { .. } => "duplicate-role".to_string(),
        E::MissingPayload { role } => format!("missing-payload-{}", role_token(*role)),
        E::UnsafePath { .. } => "unsafe-path".to_string(),
        E::UnexpectedPayload { .. } => "unexpected-payload".to_string(),
        E::InputLimitExceeded { role: None, .. } => "input-limit-exceeded".to_string(),
        E::InputLimitExceeded { role: Some(r), .. } => {
            format!("input-limit-exceeded-{}", role_token(*r))
        }
        E::LengthMismatch { role, .. } => format!("length-mismatch-{}", role_token(*role)),
        E::DigestMismatch { role, .. } => format!("digest-mismatch-{}", role_token(*role)),
        E::ReleaseIdentityMismatch { .. } => "release-identity-mismatch".to_string(),
        E::UnsupportedPackFormat { role, .. } => {
            format!("unsupported-pack-format-{}", role_token(*role))
        }
        E::PackDecode { role, .. } => format!("pack-decode-{}", role_token(*role)),
        E::TrailingPackData { role, .. } => format!("trailing-pack-data-{}", role_token(*role)),
        E::DecodeLimitExceeded { role, .. } => format!("decode-limit-exceeded-{}", role_token(*role)),
        E::PackLinkMismatch { message } => {
            let role = ["battle-text.pack", "story.pack", "codex.pack", "telling.pack"]
                .iter()
                .zip(["narration", "story", "codex", "telling"])
                .find(|(file, _)| message.starts_with(*file))
                .map_or("other", |(_, role)| role);
            format!("pack-link-mismatch-{role}")
        }
        E::InvalidRuntimeContent { role: Some(r), .. } => {
            format!("invalid-runtime-content-{}", role_token(*r))
        }
        E::InvalidRuntimeContent { role: None, .. } => "invalid-runtime-content".to_string(),
        E::EngineMismatch { .. } => "engine-mismatch".to_string(),
        E::Io { .. } => "io".to_string(),
    }
}

/// Production's answer to a directory: the verdict class, or the inspected release.
pub fn inspect_directory(root: &Path) -> Result<InspectedRelease, String> {
    inspect(root).map_err(|e| class_of(&e))
}

// ---- projection ------------------------------------------------------------------------

fn num(n: impl ToString) -> Json {
    Json::Num(n.to_string())
}

fn text(s: impl Into<String>) -> Json {
    Json::Str(s.into())
}

fn sorted(mut members: Vec<(&str, Json)>) -> Json {
    members.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    Json::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn opt(v: Option<Json>) -> Json {
    v.unwrap_or(Json::Null)
}

fn hex32(bytes: [u8; 32]) -> String {
    Digest::from(bytes).hex()
}

fn blake3_of(bytes: &[u8]) -> String {
    Digest::of(bytes).hex()
}

fn header_len(role: PayloadRole) -> usize {
    match role {
        PayloadRole::Story | PayloadRole::Codex | PayloadRole::Telling => 40,
        _ => 8,
    }
}

fn pack_projection(rel: &InspectedRelease, role: PayloadRole) -> Json {
    let bytes = rel.payload_bytes(role);
    let packs = rel.packs();
    let magic = String::from_utf8_lossy(&bytes[..4]).into_owned();
    let format = u32::from_le_bytes(bytes[4..8].try_into().expect("accepted packs have a header"));
    let (header_fingerprint, lead, extra): (Option<String>, (&str, usize), Vec<(&str, Json)>) =
        match role {
            PayloadRole::World => {
                let c = packs.content();
                let extra = if c.retired.is_empty() {
                    let endpoints: Vec<u8> = c
                        .edges
                        .iter()
                        .flat_map(|e| [e.from.0.to_le_bytes(), e.to.0.to_le_bytes()].concat())
                        .collect();
                    let names: Vec<&str> = c.monsters.iter().map(|m| m.name.as_str()).collect();
                    let stamp = c
                        .meta
                        .sources
                        .iter()
                        .find(|s| s.path == a2_base::calibration::SOURCE_PATH)
                        .map(|s| hex32(s.blake3));
                    vec![
                        ("monster_count", num(c.monsters.len())),
                        ("monster_names_blake3", text(blake3_of(names.join("\n").as_bytes()))),
                        ("stamp", opt(stamp.map(text))),
                        ("edge_count", num(c.edges.len())),
                        ("edge_endpoints_blake3", text(blake3_of(&endpoints))),
                        ("location_count", num(c.locations.len())),
                        ("meta_format", text(c.meta.format.to_string())),
                        ("meta_name_blake3", text(blake3_of(c.meta.name.as_bytes()))),
                        ("meta_name_bytes", num(c.meta.name.len())),
                        ("meta_source_count", text(c.meta.sources.len().to_string())),
                    ]
                } else {
                    Vec::new()
                };
                (None, ("retired", c.retired.len()), extra)
            }
            PayloadRole::Battle => {
                let b = packs.battle();
                let stamp = b
                    .sources
                    .iter()
                    .find(|(p, _)| p == a2_base::calibration::SOURCE_PATH)
                    .map(|(_, d)| hex32(*d));
                (
                    None,
                    ("work", b.work.len()),
                    vec![
                        ("body_count", num(b.bodies.len())),
                        ("capacity_count", num(b.capacities.len())),
                        ("mirrored_species_count", num(b.species.iter().filter(|s| s.mirrors.is_some()).count())),
                        ("part_count", num(b.bodies.iter().map(|p| p.parts.len()).sum::<usize>())),
                        ("species_count", num(b.species.len())),
                        ("stamp", opt(stamp.map(text))),
                        ("tag_count", num(b.tags.len())),
                    ],
                )
            }
            PayloadRole::Narration => {
                let n = packs.narration();
                (
                    None,
                    ("sources", n.sources.len()),
                    vec![
                        ("battle_fingerprint", text(hex32(n.battle))),
                        ("name_bytes", num(n.name.len())),
                    ],
                )
            }
            PayloadRole::Story => {
                let s = packs.story();
                (Some(hex32(s.world_fingerprint)), ("domains", s.definition.domains.len()), Vec::new())
            }
            PayloadRole::Codex => {
                let c = packs.codex();
                (Some(hex32(c.world_fingerprint)), ("items", c.lore.items.len()), Vec::new())
            }
            PayloadRole::Telling => {
                let t = packs.telling();
                (Some(hex32(t.world_fingerprint)), ("templates", t.words.templates.len()), Vec::new())
            }
            PayloadRole::BuildInputs | PayloadRole::EffectiveCalibration => {
                unreachable!("not a pack role")
            }
        };
    sorted(vec![
        ("body_bytes", num(bytes.len() - header_len(role))),
        ("extra", sorted(extra)),
        ("format", num(format)),
        ("header_fingerprint", opt(header_fingerprint.map(text))),
        ("lead", sorted(vec![("count", text(lead.1.to_string())), ("field", text(lead.0))])),
        ("magic", text(magic)),
        ("role", text(role_token(role))),
    ])
}

fn project_held(h: &Held) -> Json {
    let rel = &h.release;
    let m = rel.manifest();
    let bi = rel.build_inputs();
    let ec = rel.effective_calibration();
    let recipe = bi.identity().expect("an inspected release has a valid recipe");
    let pack_roles = [
        PayloadRole::World,
        PayloadRole::Battle,
        PayloadRole::Narration,
        PayloadRole::Story,
        PayloadRole::Codex,
        PayloadRole::Telling,
    ];
    sorted(vec![
        (
            "build_inputs",
            sorted(vec![
                ("calibration_digest", text(bi.calibration_digest.hex())),
                ("development_variant", Json::Bool(bi.development_variant.is_some())),
                ("floors", opt(bi.floors.map(num))),
                ("format", num(bi.format)),
                ("overlay_count", num(bi.overlays.len())),
                (
                    "overlay_source_count",
                    num(bi.overlays.iter().map(|g| g.sources.len()).sum::<usize>()),
                ),
                ("players", opt(bi.players.map(num))),
                (
                    "producer",
                    sorted(vec![
                        ("dirty", Json::Bool(bi.producer.dirty)),
                        ("producer_source_id", text(bi.producer.producer_source_id.hex())),
                        ("semantics_source_id", text(bi.producer.semantics_source_id.hex())),
                        (
                            "source_commit_blake3",
                            opt(bi.producer.source_commit.as_ref().map(|s| text(blake3_of(s.as_bytes())))),
                        ),
                        ("toolchain_blake3", text(blake3_of(bi.producer.toolchain.as_bytes()))),
                    ]),
                ),
                ("recipe_digest", text(recipe.hex())),
                ("source_count", num(bi.sources.len())),
            ]),
        ),
        (
            "calibration",
            sorted(vec![
                ("battle_fingerprint", text(ec.battle_fingerprint.hex())),
                ("calibration_digest", text(ec.calibration_digest.hex())),
                ("description_bytes", num(ec.calibration_description.len())),
                ("floors", Json::Arr(ec.floors.iter().map(|f| num(*f)).collect())),
                ("format", num(ec.format)),
                ("identity_bytes", num(ec.calibration_identity_hex.len() / 2)),
                ("players", num(ec.players)),
                ("profile_digest", text(ec.profile_digest.hex())),
                ("profile_format", num(ec.profile.format)),
                ("profile_parent_digest", opt(ec.profile.parent_digest.clone().map(text))),
                ("world_fingerprint", text(ec.world_fingerprint.hex())),
            ]),
        ),
        (
            "manifest",
            sorted(vec![
                ("digest", text(rel.manifest_digest().hex())),
                (
                    "engine",
                    sorted(vec![
                        ("contract", num(m.core.engine_requirement.engine_contract_version)),
                        (
                            "required_causal_features",
                            Json::Arr(
                                m.core
                                    .engine_requirement
                                    .required_causal_features
                                    .iter()
                                    .map(|f| text(blake3_of(f.as_bytes())))
                                    .collect(),
                            ),
                        ),
                        ("semantics_source_id", text(m.core.engine_requirement.semantics_source_id.hex())),
                    ]),
                ),
                (
                    "entries",
                    Json::Arr(
                        m.core
                            .entries
                            .iter()
                            .map(|e| {
                                sorted(vec![
                                    ("blake3", text(e.blake3.hex())),
                                    ("format_version", num(e.format_version)),
                                    ("length", text(e.length_decimal.clone())),
                                    ("path", text(e.path.clone())),
                                    ("role", text(role_token(e.role))),
                                ])
                            })
                            .collect(),
                    ),
                ),
                ("origin_class", text("authored")),
                ("recipe_digest", text(m.core.origin.recipe_digest.hex())),
                ("release_format", num(m.release_format)),
                ("release_id", text(m.release_id.hex())),
            ]),
        ),
        ("packs", Json::Arr(pack_roles.iter().map(|r| pack_projection(rel, *r)).collect())),
        ("schema", text(STATE_SCHEMA)),
        ("unmodeled", Json::Arr(UNMODELED.iter().map(|s| text(*s)).collect())),
    ])
}

// ---- validity --------------------------------------------------------------------------

fn field<'a>(j: &'a Json, key: &str) -> Option<&'a Json> {
    match j {
        Json::Obj(ms) => ms.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

fn path<'a>(j: &'a Json, keys: &[&str]) -> Option<&'a Json> {
    keys.iter().try_fold(j, |acc, k| field(acc, k))
}

fn as_str(j: Option<&Json>) -> Option<&str> {
    match j {
        Some(Json::Str(s)) => Some(s),
        _ => None,
    }
}

fn as_num(j: Option<&Json>) -> Option<u64> {
    match j {
        Some(Json::Num(d)) => d.parse().ok(),
        _ => None,
    }
}

fn magic_of(role: PayloadRole) -> &'static str {
    match role {
        PayloadRole::World => "A2PK",
        PayloadRole::Battle => "A2BP",
        PayloadRole::Narration => "A2BN",
        PayloadRole::Story => "A2ST",
        PayloadRole::Codex => "A2CX",
        PayloadRole::Telling => "A2TL",
        _ => "",
    }
}

const MAX_TOTAL: u64 = 128 * 1024 * 1024;

fn role_limit(role: PayloadRole) -> u64 {
    match role {
        PayloadRole::BuildInputs | PayloadRole::EffectiveCalibration => 8 * 1024 * 1024,
        _ => 32 * 1024 * 1024,
    }
}

/// The projection rules, applied to a projection the adapter was handed. These are the
/// adapter's own implementation of the rules production establishes while loading.
fn projected_violation(s: &Json) -> Option<&'static str> {
    let entries = match path(s, &["manifest", "entries"]) {
        Some(Json::Arr(e)) => e,
        _ => return Some("entries-roster"),
    };
    let roles: Vec<Option<&str>> = entries.iter().map(|e| as_str(field(e, "role"))).collect();
    if roles != PayloadRole::ALL.iter().map(|r| Some(role_token(*r))).collect::<Vec<_>>() {
        return Some("entries-roster");
    }
    let mut total = 0u64;
    for (e, role) in entries.iter().zip(PayloadRole::ALL) {
        if as_str(field(e, "path")) != Some(role.filename()) {
            return Some("entries-roster");
        }
        if as_num(field(e, "format_version")) != Some(u64::from(role.format_version())) {
            return Some("entries-roster");
        }
        let Some(l) = as_str(field(e, "length")) else { return Some("entries-lengths") };
        if l.is_empty() || !l.bytes().all(|b| b.is_ascii_digit()) || (l.len() > 1 && l.starts_with('0')) {
            return Some("entries-lengths");
        }
        let Ok(n) = l.parse::<u64>() else { return Some("entries-lengths") };
        if n > role_limit(role) {
            return Some("entries-lengths");
        }
        total += n;
    }
    if total > MAX_TOTAL {
        return Some("entries-lengths");
    }
    let entry = |r: PayloadRole| entries.iter().find(|e| as_str(field(e, "role")) == Some(role_token(r)));
    let digest_of = |r: PayloadRole| entry(r).and_then(|e| as_str(field(e, "blake3")));
    let len_of = |r: PayloadRole| {
        entry(r).and_then(|e| as_str(field(e, "length"))).and_then(|l| l.parse::<u64>().ok())
    };
    let Some(Json::Arr(packs)) = field(s, "packs") else { return Some("frame-formats") };
    for p in packs {
        let Some(role) = as_str(field(p, "role")).and_then(|t| PayloadRole::ALL.into_iter().find(|r| role_token(*r) == t))
        else {
            return Some("frame-formats");
        };
        if as_num(field(p, "format")) != Some(u64::from(role.format_version())) {
            return Some("frame-formats");
        }
        if as_str(field(p, "magic")) != Some(magic_of(role)) {
            return Some("frame-formats");
        }
        match as_num(field(p, "body_bytes")) {
            Some(b) if len_of(role) == Some(b + header_len(role) as u64) => {}
            _ => return Some("frame-formats"),
        }
        if header_len(role) == 40 && as_str(field(p, "header_fingerprint")) != digest_of(PayloadRole::World) {
            return Some("links");
        }
        if role == PayloadRole::Narration
            && as_str(path(p, &["extra", "battle_fingerprint"])) != digest_of(PayloadRole::Battle)
        {
            return Some("links");
        }
    }
    if as_str(path(s, &["calibration", "world_fingerprint"])) != digest_of(PayloadRole::World)
        || as_str(path(s, &["calibration", "battle_fingerprint"])) != digest_of(PayloadRole::Battle)
    {
        return Some("links");
    }
    if as_str(path(s, &["calibration", "calibration_digest"]))
        != as_str(path(s, &["build_inputs", "calibration_digest"]))
        || as_str(path(s, &["manifest", "engine", "semantics_source_id"]))
            != as_str(path(s, &["build_inputs", "producer", "semantics_source_id"]))
        || as_str(path(s, &["manifest", "recipe_digest"])) != as_str(path(s, &["build_inputs", "recipe_digest"]))
    {
        return Some("identity");
    }
    None
}

/// The rules, checked against what production holds.
fn held_violation(h: &Held) -> Option<&'static str> {
    let rel = &h.release;
    let m = rel.manifest();
    if m.core.validate().is_err() {
        return Some("entries-roster");
    }
    let packs = rel.packs();
    let world = Digest::from(packs.content().fingerprint());
    let battle = Digest::from(packs.battle().fingerprint());
    for e in &m.core.entries {
        let bytes = rel.payload_bytes(e.role);
        if e.role == PayloadRole::BuildInputs || e.role == PayloadRole::EffectiveCalibration {
            continue;
        }
        let format = u32::from_le_bytes(bytes[4..8].try_into().expect("accepted packs have a header"));
        if &bytes[..4] != magic_of(e.role).as_bytes()
            || format != e.role.format_version()
            || e.length().ok() != Some(bytes.len() as u64)
        {
            return Some("frame-formats");
        }
    }
    let ec = rel.effective_calibration();
    let linked = Digest::from(packs.narration().battle) == battle
        && [packs.story().world_fingerprint, packs.codex().world_fingerprint, packs.telling().world_fingerprint]
            .into_iter()
            .all(|f| Digest::from(f) == world)
        && ec.world_fingerprint == world
        && ec.battle_fingerprint == battle;
    if !linked {
        return Some("links");
    }
    let bi = rel.build_inputs();
    if ec.calibration_digest != bi.calibration_digest
        || m.core.engine_requirement.semantics_source_id != bi.producer.semantics_source_id
        || bi.identity().ok() != Some(m.core.origin.recipe_digest)
        || m.validate().is_err()
    {
        return Some("identity");
    }
    None
}

// ---- stepping --------------------------------------------------------------------------

fn host_descriptor(args: &Json) -> Result<(u64, Vec<String>, String, String), ErrorCode> {
    let Json::Obj(top) = args else { return Err(ErrorCode::WrongType) };
    keys_exact(top, &["host"])?;
    let Json::Obj(h) = &top[0].1 else { return Err(ErrorCode::WrongType) };
    keys_exact(
        h,
        &["engine_contract_version", "required_causal_features", "semantics_source_id", "supported_time_contract"],
    )?;
    let (Json::Str(c), Json::Arr(fs), Json::Str(sem), Json::Str(t)) = (&h[0].1, &h[1].1, &h[2].1, &h[3].1)
    else {
        return Err(ErrorCode::WrongType);
    };
    if !(c == "0" || (!c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()) && !c.starts_with('0'))) {
        return Err(ErrorCode::MalformedNumber);
    }
    let contract: u64 = c.parse().map_err(|_| ErrorCode::OutOfRange)?;
    let features = fs
        .iter()
        .map(|f| match f {
            Json::Str(s) => Ok(s.clone()),
            _ => Err(ErrorCode::WrongType),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((contract, features, sem.clone(), t.clone()))
}

fn archive_body(h: &Held) -> Result<Json, String> {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let base = evidence_root().join("archive");
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let dir = base.join(format!("{}-{n}", std::process::id()));
    h.release.write_to(&dir).map_err(|e| class_of(&e))?;
    let digest_of = |name: &str| -> Result<String, String> {
        std::fs::read(dir.join(name)).map(|b| blake3_of(&b)).map_err(|e| e.to_string())
    };
    let payloads: Result<Vec<Json>, String> = PayloadRole::ALL
        .iter()
        .map(|r| {
            Ok(sorted(vec![("blake3", text(digest_of(r.filename())?)), ("role", text(role_token(*r)))]))
        })
        .collect();
    let manifest = digest_of("release.json");
    // The copy is scratch evidence: removed whatever happened.
    let _ = std::fs::remove_dir_all(&dir);
    Ok(sorted(vec![("manifest_digest", text(manifest?)), ("payloads", Json::Arr(payloads?))]))
}

fn valid_reference(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 200
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
        && !s.starts_with('/')
        && s.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

impl ReleaseDomain {
    fn project(&self, st: &State) -> Json {
        match st {
            State::Held(h) => project_held(h),
            State::Projected(j) => j.clone(),
        }
    }
}

impl Driver for ReleaseDomain {
    type State = State;

    fn name(&self) -> &'static str {
        "release"
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        // Exhaustive destructuring keeps this list in step with the struct.
        fn _exhaustive(h: &Held) {
            let Held { root: _, release: _ } = h;
        }
        vec![
            FieldCoverage {
                field: "release",
                status: FieldStatus::Projected("manifest"),
            },
            FieldCoverage {
                field: "root",
                status: FieldStatus::Omitted("where the directory lives is the request's, not the release's"),
            },
        ]
    }

    fn init(&self, params: &Json) -> Result<State, StartError> {
        let Json::Obj(ms) = params else { return Err(StartError::Malformed(ErrorCode::WrongType)) };
        match ms.iter().find(|(k, _)| k == "schema") {
            Some((_, Json::Str(s))) => {
                if s != PARAMS_SCHEMA {
                    return Err(StartError::Unsupported("schema-version".to_string()));
                }
            }
            _ => return Err(StartError::Malformed(ErrorCode::WrongType)),
        }
        keys_exact(ms, &["release", "schema"]).map_err(StartError::Malformed)?;
        let Json::Str(reference) = &ms[0].1 else {
            return Err(StartError::Malformed(ErrorCode::WrongType));
        };
        if !valid_reference(reference) {
            return Err(StartError::Malformed(ErrorCode::OutOfRange));
        }
        let root = evidence_root().join(reference);
        match inspect_directory(&root) {
            Ok(release) => Ok(State::Held(Box::new(Held { root, release }))),
            Err(class) => Err(StartError::Refused(class)),
        }
    }

    fn load(&self, projection: &Json) -> Result<State, StartError> {
        match as_str(field(projection, "schema")) {
            Some(STATE_SCHEMA) => Ok(State::Projected(projection.clone())),
            Some(_) => Err(StartError::Unsupported("schema-version".to_string())),
            None => Err(StartError::Malformed(ErrorCode::WrongType)),
        }
    }

    fn project(&self, state: &State) -> Json {
        ReleaseDomain::project(self, state)
    }

    fn validity(&self, state: &State) -> Result<(), String> {
        let v = match state {
            State::Held(h) => held_violation(h),
            State::Projected(j) => projected_violation(j),
        };
        v.map_or(Ok(()), |rule| Err(rule.to_string()))
    }

    fn step(&self, state: &mut State, input: &Json, _random: &mut Random) -> Result<Stepped, ErrorCode> {
        let Json::Obj(top) = input else { return Err(ErrorCode::WrongType) };
        let [(name, args)] = top.as_slice() else { return Err(ErrorCode::WrongType) };
        let done = |result: ResultClass| Stepped { input: input.clone(), result, events: Vec::new() };
        let ok = || ResultClass::Applied(Json::Obj(Vec::new()));
        match name.as_str() {
            "execute" => {
                let (contract, features, sem, time) = host_descriptor(args)?;
                let same = match state {
                    State::Held(h) => {
                        // Production decides: the descriptor the host presents against the
                        // manifest's requirement, through `into_execution`.
                        let host = match (u32::try_from(contract), Digest::parse(&sem)) {
                            (Ok(c), Ok(d)) => Some(EngineDescriptor {
                                engine_contract_version: c,
                                semantics_source_id: d,
                                required_causal_features: features.clone(),
                                supported_time_contract: time.clone(),
                            }),
                            _ => None,
                        };
                        host.is_some_and(|host| h.release.clone().into_execution(&host).is_ok())
                    }
                    State::Projected(j) => {
                        let engine = field(j, "manifest").and_then(|m| field(m, "engine"));
                        let hashed: Vec<Json> = features.iter().map(|f| text(blake3_of(f.as_bytes()))).collect();
                        as_num(engine.and_then(|e| field(e, "contract"))) == Some(contract)
                            && as_str(engine.and_then(|e| field(e, "semantics_source_id"))) == Some(sem.as_str())
                            && engine.and_then(|e| field(e, "required_causal_features")) == Some(&Json::Arr(hashed))
                            && time == "checked-u32-minutes-subminute-millis-v2"
                    }
                };
                Ok(done(if same { ok() } else { ResultClass::Refused("engine-mismatch".to_string()) }))
            }
            "archive" => {
                let Json::Obj(a) = args else { return Err(ErrorCode::WrongType) };
                keys_exact(a, &[])?;
                let body = match state {
                    State::Held(h) => archive_body(h).map_err(|_| ErrorCode::OutOfRange)?,
                    State::Projected(j) => {
                        let payloads = match path(j, &["manifest", "entries"]) {
                            Some(Json::Arr(es)) => es
                                .iter()
                                .map(|e| {
                                    sorted(vec![
                                        ("blake3", field(e, "blake3").cloned().unwrap_or(Json::Null)),
                                        ("role", field(e, "role").cloned().unwrap_or(Json::Null)),
                                    ])
                                })
                                .collect(),
                            _ => return Err(ErrorCode::WrongType),
                        };
                        let digest = path(j, &["manifest", "digest"]).cloned().ok_or(ErrorCode::WrongType)?;
                        sorted(vec![("manifest_digest", digest), ("payloads", Json::Arr(payloads))])
                    }
                };
                Ok(done(ResultClass::Applied(body)))
            }
            "attest" => {
                let Json::Obj(a) = args else { return Err(ErrorCode::WrongType) };
                keys_exact(a, &["manifest_digest", "release_id"])?;
                let (Json::Str(digest), Json::Str(id)) = (&a[0].1, &a[1].1) else {
                    return Err(ErrorCode::WrongType);
                };
                let (state_id, state_digest) = match state {
                    State::Held(h) => (Some(h.release.id().hex()), Some(h.release.manifest_digest().hex())),
                    State::Projected(j) => (
                        as_str(path(j, &["manifest", "release_id"])).map(str::to_string),
                        as_str(path(j, &["manifest", "digest"])).map(str::to_string),
                    ),
                };
                let result = if state_id.as_deref() != Some(id.as_str()) {
                    ResultClass::Refused("stale-release-id".to_string())
                } else if state_digest.as_deref() != Some(digest.as_str()) {
                    ResultClass::Refused("stale-manifest-digest".to_string())
                } else {
                    ok()
                };
                Ok(done(result))
            }
            "drift" => {
                let Json::Obj(a) = args else { return Err(ErrorCode::WrongType) };
                keys_exact(a, &["role"])?;
                let Json::Str(r) = &a[0].1 else { return Err(ErrorCode::WrongType) };
                let role = PayloadRole::ALL
                    .into_iter()
                    .find(|x| role_token(*x) == r)
                    .ok_or(ErrorCode::WrongType)?;
                if let State::Held(h) = state {
                    use std::io::Write;
                    let mut f = std::fs::OpenOptions::new()
                        .append(true)
                        .open(h.root.join(role.filename()))
                        .map_err(|_| ErrorCode::OutOfRange)?;
                    f.write_all(&[0]).map_err(|_| ErrorCode::OutOfRange)?;
                }
                Ok(done(ok()))
            }
            "relocate" => {
                let Json::Obj(a) = args else { return Err(ErrorCode::WrongType) };
                keys_exact(a, &[])?;
                if let State::Held(h) = state {
                    let moved = h.root.with_extension("moved");
                    let _ = std::fs::remove_dir_all(&moved);
                    std::fs::rename(&h.root, &moved).map_err(|_| ErrorCode::OutOfRange)?;
                }
                Ok(done(ok()))
            }
            _ => Err(ErrorCode::UnknownOp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{V2_LIMITS, parse_record_with};

    /// The projection of a release as the protocol fixtures carry it (literal copy of the
    /// `rel-valid` state, so the test needs no file).
    const VALID: &str = r#"{"build_inputs":{"calibration_digest":"3041855bdee1fea762cc25ec90f82305b2e0a47e7bcc4cb41061f4ebdf825369","development_variant":false,"floors":null,"format":1,"overlay_count":0,"overlay_source_count":0,"players":null,"producer":{"dirty":false,"producer_source_id":"f798f92a95552dbff867db9861c06161694b62e24993855cd02db7f5f37add1c","semantics_source_id":"eae9632c81c45bfb9699e9f7d7cae34def8bb1dc5c7f978a4b50ff15c6319648","source_commit_blake3":"fabb54067d7e9722a5acf6f47a93ecfad3b2aef6d5b5b3ca0b94d6d80f2fc311","toolchain_blake3":"f093dc771e87d7862ba1cdcf03ad3920304524b1b4f0db979061515b4a239654"},"recipe_digest":"c59ac4399a8d2aa61060e36b18de3b90761df815a845bba008d663f90015049f","source_count":7350},"calibration":{"battle_fingerprint":"9fc11a50d24f0b5e4162199ad11aa34c408e19cebc72edd154cdf6b4b2e0be18","calibration_digest":"3041855bdee1fea762cc25ec90f82305b2e0a47e7bcc4cb41061f4ebdf825369","description_bytes":33116,"floors":[1,2,3,4,5,6,7,8,9,10],"format":2,"identity_bytes":1577,"players":200,"profile_digest":"f253ed9074f71dabf4504d51adfee65894e10e1e50ca82066827feb717e8765b","profile_format":1,"profile_parent_digest":null,"world_fingerprint":"16184151d1e87969840b8aebcddc28322bcee4046af749ffc9dafa39877a4c6a"},"manifest":{"digest":"d6e94c6e7fa05baa90f003f75391b67c6eab8c58c2f04b5ffe7d53649b6e604b","engine":{"contract":1,"required_causal_features":[],"semantics_source_id":"eae9632c81c45bfb9699e9f7d7cae34def8bb1dc5c7f978a4b50ff15c6319648"},"entries":[{"blake3":"c59ac4399a8d2aa61060e36b18de3b90761df815a845bba008d663f90015049f","format_version":1,"length":"899284","path":"build-inputs.json","role":"build-inputs"},{"blake3":"f5a00780218d651d2715194c5d070bfeb045af1af9915c248c62bdc35b8ca081","format_version":2,"length":"59973","path":"effective-calibration.json","role":"effective-calibration"},{"blake3":"16184151d1e87969840b8aebcddc28322bcee4046af749ffc9dafa39877a4c6a","format_version":85,"length":"500008","path":"content.pack","role":"world"},{"blake3":"9fc11a50d24f0b5e4162199ad11aa34c408e19cebc72edd154cdf6b4b2e0be18","format_version":17,"length":"187146","path":"battle.pack","role":"battle"},{"blake3":"efe0e36271eff8709b20c0419c0718a24f345421a442f5b8883dfb28554f41e9","format_version":16,"length":"157209","path":"battle-text.pack","role":"narration"},{"blake3":"fceed0982a26b1cbedb3696242403f8715a8bafd751a126fe06d6a58fc6f74aa","format_version":9,"length":"165470","path":"story.pack","role":"story"},{"blake3":"e043f01724c2f6ea3907d1c21c9450f76d68b79f8ad8147178deb4f00991bc75","format_version":4,"length":"11467384","path":"codex.pack","role":"codex"},{"blake3":"1460f0f336947112e6345e7b6ae4c8591abfb7fa7fa3f7e97ab41ca4ab327d02","format_version":5,"length":"214633","path":"telling.pack","role":"telling"}],"origin_class":"authored","recipe_digest":"c59ac4399a8d2aa61060e36b18de3b90761df815a845bba008d663f90015049f","release_format":1,"release_id":"0e0167ad70ef5fb5e8fecff976e63f885492defd8297060e6ac0873517880d7b"},"packs":[{"body_bytes":500000,"extra":{"meta_format":"85","meta_name_blake3":"914c2a1df5dcf7d51fdfa65a9368413f852217efed57e04bf16fe0dcb7c170f8","meta_name_bytes":7,"meta_source_count":"440"},"format":85,"header_fingerprint":null,"lead":{"count":"0","field":"retired"},"magic":"A2PK","role":"world"},{"body_bytes":187138,"extra":{},"format":17,"header_fingerprint":null,"lead":{"count":"29","field":"work"},"magic":"A2BP","role":"battle"},{"body_bytes":157201,"extra":{"battle_fingerprint":"9fc11a50d24f0b5e4162199ad11aa34c408e19cebc72edd154cdf6b4b2e0be18","name_bytes":7},"format":16,"header_fingerprint":null,"lead":{"count":"197","field":"sources"},"magic":"A2BN","role":"narration"},{"body_bytes":165430,"extra":{},"format":9,"header_fingerprint":"16184151d1e87969840b8aebcddc28322bcee4046af749ffc9dafa39877a4c6a","lead":{"count":"38","field":"domains"},"magic":"A2ST","role":"story"},{"body_bytes":11467344,"extra":{},"format":4,"header_fingerprint":"16184151d1e87969840b8aebcddc28322bcee4046af749ffc9dafa39877a4c6a","lead":{"count":"1741","field":"items"},"magic":"A2CX","role":"codex"},{"body_bytes":214593,"extra":{},"format":5,"header_fingerprint":"16184151d1e87969840b8aebcddc28322bcee4046af749ffc9dafa39877a4c6a","lead":{"count":"2735","field":"templates"},"magic":"A2TL","role":"telling"}],"schema":"release/1","unmodeled":["calibration.identity-bytes","calibration.players-floors","packs.body","profile.controls"]}"#;

    fn fixture_projection() -> Json {
        let line = format!("{{\"v\":2,\"state\":{VALID}}}");
        let Json::Obj(top) = parse_record_with(&line, V2_LIMITS).expect("projection parses") else {
            panic!("record is an object")
        };
        top.into_iter().find(|(k, _)| k == "state").expect("state member").1
    }

    fn set(j: &mut Json, steps: &[&str], value: Json) {
        let mut cur = j;
        for (i, key) in steps.iter().enumerate() {
            let Json::Obj(ms) = cur else { panic!("not an object at {key}") };
            let slot = &mut ms.iter_mut().find(|(k, _)| k == key).expect("member").1;
            if i + 1 == steps.len() {
                *slot = value;
                return;
            }
            cur = slot;
        }
    }

    #[test]
    fn a_valid_projection_violates_no_rule() {
        assert_eq!(projected_violation(&fixture_projection()), None);
    }

    #[test]
    fn every_modeled_release_field_has_an_honest_transition_projection_class() {
        let extraction: serde_json::Value = serde_json::from_str(include_str!("../../../extraction/release.json"))
            .expect("release extraction register parses");
        let entries = extraction["entries"].as_array().expect("release extraction entries");
        let modeled: Vec<_> = entries
            .iter()
            .filter(|entry| entry["status"] == "modeled")
            .collect();
        assert_eq!(modeled.len(), 63);
        for entry in modeled {
            let production = entry["production"].as_str().expect("production field name");
            assert!(entry["spec"].as_str().is_some(), "{production} has no independent-reader field");
            assert!(extraction_projection(production).is_some(), "{production} has no transition projection classification");
        }
        assert!(matches!(extraction_projection("EdgeDef.from"), Some(ExtractionProjection::Summary { .. })));
        assert!(matches!(extraction_projection("DevelopmentVariant.numeric_override"), Some(ExtractionProjection::NotExported { .. })));
        assert!(matches!(extraction_projection("PayloadEntry.blake3"), Some(ExtractionProjection::Exact { .. })));
    }

    #[test]
    fn safety_tagged_release_field_census_matches_the_register() {
        let extraction: serde_json::Value = serde_json::from_str(include_str!("../../../extraction/release.json"))
            .expect("release extraction register parses");
        let entries = extraction["entries"].as_array().expect("release extraction entries");
        let safety: Vec<_> = entries
            .iter()
            .filter(|entry| entry["reason"].as_str().is_some_and(|reason| reason.contains("safety:")))
            .collect();
        assert_eq!(entries.len(), 6490);
        assert_eq!(safety.len(), 2748);
        assert_eq!(safety.iter().filter(|entry| entry["status"] == "parsed-unmodeled").count(), 2747);
        assert_eq!(safety.iter().filter(|entry| entry["status"] == "omitted").count(), 1);
    }

    #[test]
    fn each_projection_rule_names_its_violation() {
        let zero = || text("0".repeat(64));
        let cases: [(&[&str], Json, &str); 3] = [
            (&["calibration", "world_fingerprint"], zero(), "links"),
            (&["manifest", "recipe_digest"], zero(), "identity"),
            (&["calibration", "calibration_digest"], zero(), "identity"),
        ];
        for (path, value, rule) in cases {
            let mut j = fixture_projection();
            set(&mut j, path, value);
            assert_eq!(projected_violation(&j), Some(rule), "{path:?}");
        }
    }

    #[test]
    fn failure_classes_name_variant_role_and_reason() {
        let invalid = |m: &str| ReleaseError::InvalidManifest { message: m.to_string() };
        assert_eq!(class_of(&invalid("payload entries are not in canonical role order")), "invalid-manifest-entry-order");
        assert_eq!(class_of(&invalid("content.pack length is not canonical decimal")), "invalid-manifest-length-not-canonical");
        assert_eq!(class_of(&invalid("a message nobody wrote")), "invalid-manifest-other");
        assert_eq!(
            class_of(&ReleaseError::DuplicateField { payload: "build-inputs.json".into(), field: "x".into() }),
            "duplicate-field-build-inputs"
        );
        assert_eq!(
            class_of(&ReleaseError::LengthMismatch { role: PayloadRole::Telling, expected: 1, observed: 2 }),
            "length-mismatch-telling"
        );
        assert_eq!(
            class_of(&ReleaseError::PackLinkMismatch { message: "story.pack world fingerprint x, expected y".into() }),
            "pack-link-mismatch-story"
        );
    }

    #[test]
    fn stale_attestation_reuse_is_refused() {
        let projection = fixture_projection();
        let manifest_digest = text("0".repeat(64));
        let release_id = path(&projection, &["manifest", "release_id"])
            .and_then(|value| as_str(Some(value)))
            .expect("fixture release id")
            .to_string();
        let mut state = State::Projected(projection);
        let input = Json::Obj(vec![(
            "attest".to_string(),
            sorted(vec![("manifest_digest", manifest_digest), ("release_id", text(release_id))]),
        )]);
        let mut random = Random::new(&[]);
        let stepped = DOMAIN.step(&mut state, &input, &mut random).expect("attestation input is valid");
        assert_eq!(stepped.result, ResultClass::Refused("stale-manifest-digest".to_string()));
    }

    #[test]
    fn references_stay_inside_the_evidence_root() {
        for ok in ["release/shipped", "release/corpus/a-b_c.d"] {
            assert!(valid_reference(ok), "{ok}");
        }
        for bad in ["", "/etc", "release/../x", "release//x", "./x", "a b", "release\\x"] {
            assert!(!valid_reference(bad), "{bad:?}");
        }
    }

    /// Pins production's world-save header to the independent reader's supported version.
    #[test]
    fn world_snapshot_bytes_roundtrip_and_old_format_is_refused() {
        let content = a2_content::Content::empty("snapshot-format-test");
        let battle = a2_battle::BattlePack::default();
        let world = a2_sim::World::new(&content, &battle, 9);
        let snapshot = world.snapshot();

        assert_eq!(&snapshot[..4], b"A2SV");
        assert_eq!(u32::from_le_bytes(snapshot[4..8].try_into().expect("snapshot header")), 77);
        let restored = a2_sim::World::restore(&content, &battle, &snapshot).expect("current snapshot restores");
        assert_eq!(restored.snapshot(), snapshot, "restoring preserves the canonical state slice");

        let mut old_format = snapshot;
        old_format[4..8].copy_from_slice(&76_u32.to_le_bytes());
        assert_eq!(
            a2_sim::World::restore(&content, &battle, &old_format).unwrap_err(),
            "snapshot format 76, expected 77",
        );
    }
}

#[cfg(test)]
mod relocated {
    use super::*;

    /// REL-10 against the real loader: a release inspected from a working directory that
    /// holds no authoring tree and a relocated copy is accepted with the same identifier.
    /// Needs the built release under test (`A2_CARDINAL` build into the evidence root).
    #[test]
    #[ignore = "needs the release under test built under the evidence root"]
    fn a_relocated_release_loads_with_no_authoring_tree() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = root.join(evidence_root()).join("release/shipped");
        let scratch_root = root.join(".work/tmp");
        std::fs::create_dir_all(&scratch_root).expect("create ignored test scratch root");
        static NEXT_RELOCATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let elsewhere = scratch_root.join(format!(
            "a2-relocated-{}-{}",
            std::process::id(),
            NEXT_RELOCATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&elsewhere).expect("create isolated relocation directory");
        let copy = elsewhere.join("moved-release");
        std::fs::create_dir_all(&copy).expect("create copy");
        for entry in std::fs::read_dir(&source).expect("built release") {
            let entry = entry.expect("entry");
            std::fs::copy(entry.path(), copy.join(entry.file_name())).expect("copy file");
        }
        let original = inspect_directory(&source).expect("original loads");
        let moved = inspect_directory(&copy).expect("relocated copy loads");
        assert_eq!(original.id(), moved.id());
        assert_eq!(original.manifest_digest(), moved.manifest_digest());
        std::fs::remove_dir_all(&elsewhere).expect("clean up");
    }
}
