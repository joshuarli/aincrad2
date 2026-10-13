//! Independent checks for the release extraction boundary.
//!
//! This module owns policy only. Callers read the field census, the production
//! projection map, the observed projection and reader inventory before passing
//! those typed values here.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ValueKind {
    Bool,
    Text,
    Unsigned,
    SignedDecimal,
    Digest,
    Enum,
    Record,
    Sequence,
    Presence,
    Count,
    ByteLength,
    JsonTree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    None,
    Bytes,
    Characters,
    Items,
    Population,
    FloorNumber,
    PackFormat,
    ContentId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Identity {
    None,
    ReleaseId,
    PayloadBytes,
    Recipe,
    Calibration,
    CalibrationProfile,
    ProfileParent,
    WorldPack,
    BattlePack,
    EngineSemantics,
    Producer,
    ProducerCommit,
    Toolchain,
    SourceFile,
    SourceGeneration,
    EdgeId,
    LocationId,
    EncounterTableId,
    EdgeEndpointsHash,
    CausalFeature,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Order {
    None,
    Preserved,
    SortedUnique,
    PayloadRole,
    DenseIndex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum VariantSet {
    None,
    PayloadRole,
    OriginClass,
    Subsystem,
}

/// A normalized value shape. Rust widths and Lean bounds use the same `bits` value;
/// this records the value domain, not either language's storage representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Shape {
    pub kind: ValueKind,
    pub bits: Option<u16>,
    pub unit: Unit,
    pub identity: Identity,
    pub order: Order,
    pub variants: VariantSet,
    pub optional: bool,
    pub element: Option<ValueKind>,
    pub element_bits: Option<u16>,
    pub element_unit: Unit,
    pub element_identity: Identity,
    pub element_variants: VariantSet,
    pub generation: Option<u64>,
    pub detail: &'static str,
}

impl Shape {
    pub const fn new(kind: ValueKind) -> Self {
        Self {
            kind,
            bits: None,
            unit: Unit::None,
            identity: Identity::None,
            order: Order::None,
            variants: VariantSet::None,
            optional: false,
            element: None,
            element_bits: None,
            element_unit: Unit::None,
            element_identity: Identity::None,
            element_variants: VariantSet::None,
            generation: None,
            detail: "",
        }
    }

    pub const fn unsigned(bits: u16, unit: Unit) -> Self {
        Self {
            kind: ValueKind::Unsigned,
            bits: Some(bits),
            unit,
            identity: Identity::None,
            order: Order::None,
            variants: VariantSet::None,
            optional: false,
            element: None,
            element_bits: None,
            element_unit: Unit::None,
            element_identity: Identity::None,
            element_variants: VariantSet::None,
            generation: None,
            detail: "",
        }
    }

    pub const fn digest(identity: Identity) -> Self {
        Self {
            kind: ValueKind::Digest,
            bits: Some(256),
            unit: Unit::None,
            identity,
            order: Order::None,
            variants: VariantSet::None,
            optional: false,
            element: None,
            element_bits: None,
            element_unit: Unit::None,
            element_identity: Identity::None,
            element_variants: VariantSet::None,
            generation: None,
            detail: "blake3",
        }
    }

    pub const fn enum_set(set: VariantSet, order: Order) -> Self {
        Self {
            kind: ValueKind::Enum,
            bits: None,
            unit: Unit::None,
            identity: Identity::None,
            order,
            variants: set,
            optional: false,
            element: None,
            element_bits: None,
            element_unit: Unit::None,
            element_identity: Identity::None,
            element_variants: VariantSet::None,
            generation: None,
            detail: "",
        }
    }

    pub const fn container(kind: ValueKind, element: ValueKind, order: Order, detail: &'static str) -> Self {
        Self {
            kind,
            bits: None,
            unit: Unit::None,
            identity: Identity::None,
            order,
            variants: VariantSet::None,
            optional: false,
            element: Some(element),
            element_bits: None,
            element_unit: Unit::None,
            element_identity: Identity::None,
            element_variants: VariantSet::None,
            generation: None,
            detail,
        }
    }

    pub const fn record(name: &'static str) -> Self {
        let mut shape = Self::new(ValueKind::Record);
        shape.detail = name;
        shape
    }

    pub const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub const fn with_identity(mut self, identity: Identity) -> Self {
        self.identity = identity;
        self
    }

    pub const fn with_generation(mut self, generation: u64) -> Self {
        self.generation = Some(generation);
        self
    }

    pub const fn with_unit(mut self, unit: Unit) -> Self {
        self.unit = unit;
        self
    }

    pub const fn with_order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }

    pub const fn with_element_unsigned(mut self, bits: u16, unit: Unit) -> Self {
        self.element_bits = Some(bits);
        self.element_unit = unit;
        self
    }

    pub const fn with_element_variants(mut self, variants: VariantSet) -> Self {
        self.element_variants = variants;
        self
    }

    pub const fn with_element_digest(mut self, identity: Identity) -> Self {
        self.element_bits = Some(256);
        self.element_identity = identity;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectionClass {
    Exact,
    Summary,
    NotExported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectionClaim {
    pub class: ProjectionClass,
    pub path: Option<&'static str>,
    pub reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldContract {
    pub production: &'static str,
    pub reader: &'static str,
    pub source: Shape,
    pub reader_shape: Shape,
    pub claim: ProjectionClaim,
    pub projected_shape: Option<Shape>,
    pub projected_components: &'static [ProjectionComponent],
    pub example: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectionComponent {
    pub path: &'static str,
    pub shape: Shape,
}

const TEXT: Shape = Shape::new(ValueKind::Text);
const BOOL: Shape = Shape::new(ValueKind::Bool);
const U8_FLOOR: Shape = Shape::unsigned(8, Unit::FloorNumber);
const U16_POPULATION: Shape = Shape::unsigned(16, Unit::Population);
const U16_LEVEL: Shape = Shape::unsigned(16, Unit::None);
const U32_FORMAT: Shape = Shape::unsigned(32, Unit::PackFormat);
const U32_CONTRACT: Shape = Shape::unsigned(32, Unit::None);
const U32_VARIANT_FORMAT: Shape = Shape::unsigned(32, Unit::None);
const OPT_U8_FLOOR: Shape = U8_FLOOR.optional();
const OPT_U16_POPULATION: Shape = U16_POPULATION.optional();
const OVERLAY_SEQUENCE: Shape = Shape::container(ValueKind::Sequence, ValueKind::Record, Order::Preserved, "SourceGroup");
const SOURCE_SEQUENCE: Shape = Shape::container(ValueKind::Sequence, ValueKind::Record, Order::SortedUnique, "SourceInput by path");
const ROLE_SEQUENCE: Shape = Shape::container(ValueKind::Sequence, ValueKind::Record, Order::PayloadRole, "PayloadEntry");
const RELEASE_ID: Shape = Shape::digest(Identity::ReleaseId);
const PAYLOAD_DIGEST: Shape = Shape::digest(Identity::PayloadBytes);
const RECIPE_DIGEST: Shape = Shape::digest(Identity::Recipe);
const CALIBRATION_DIGEST: Shape = Shape::digest(Identity::Calibration);
const PROFILE_DIGEST: Shape = Shape::digest(Identity::CalibrationProfile);
const WORLD_FINGERPRINT: Shape = Shape::digest(Identity::WorldPack);
const BATTLE_FINGERPRINT: Shape = Shape::digest(Identity::BattlePack);
const SEMANTICS_ID: Shape = Shape::digest(Identity::EngineSemantics);
const PRODUCER_ID: Shape = Shape::digest(Identity::Producer);
const SOURCE_DIGEST: Shape = Shape::digest(Identity::SourceFile);
const ROLE: Shape = Shape::enum_set(VariantSet::PayloadRole, Order::PayloadRole);
const ORIGIN: Shape = Shape::enum_set(VariantSet::OriginClass, Order::None);
const SUBSYSTEMS: Shape = Shape::container(ValueKind::Sequence, ValueKind::Enum, Order::Preserved, "Subsystem")
    .with_element_variants(VariantSet::Subsystem);
const OPTIONAL_VARIANT: Shape = Shape::record("DevelopmentVariant").optional();
const OPTIONAL_DIGEST: Shape = Shape::digest(Identity::ProfileParent).optional();
const LENGTH_TEXT: Shape = Shape {
    kind: ValueKind::Text,
    bits: Some(64),
    unit: Unit::Bytes,
    identity: Identity::None,
    order: Order::None,
    variants: VariantSet::None,
    optional: false,
    element: None,
    element_bits: None,
    element_unit: Unit::None,
    element_identity: Identity::None,
    element_variants: VariantSet::None,
    generation: None,
    detail: "canonical unsigned decimal",
};
const COUNT_ITEMS: Shape = Shape {
    kind: ValueKind::Count,
    bits: Some(64),
    unit: Unit::Items,
    identity: Identity::None,
    order: Order::None,
    variants: VariantSet::None,
    optional: false,
    element: None,
    element_bits: None,
    element_unit: Unit::None,
    element_identity: Identity::None,
    element_variants: VariantSet::None,
    generation: None,
    detail: "",
};
const DESCRIPTION_BYTES: Shape = Shape {
    kind: ValueKind::ByteLength,
    bits: Some(64),
    unit: Unit::Bytes,
    identity: Identity::None,
    order: Order::None,
    variants: VariantSet::None,
    optional: false,
    element: None,
    element_bits: None,
    element_unit: Unit::None,
    element_identity: Identity::None,
    element_variants: VariantSet::None,
    generation: None,
    detail: "UTF-8 bytes",
};
const IDENTITY_BYTES: Shape = DESCRIPTION_BYTES;
const HASHED_EDGE_ENDPOINTS: Shape = Shape::digest(Identity::EdgeEndpointsHash);

const fn exact(
    production: &'static str,
    reader: &'static str,
    shape: Shape,
    path: &'static str,
    example: &'static str,
) -> FieldContract {
    FieldContract {
        production,
        reader,
        source: shape,
        reader_shape: shape,
        claim: ProjectionClaim { class: ProjectionClass::Exact, path: Some(path), reason: None },
        projected_shape: Some(shape),
        projected_components: &[],
        example,
    }
}

const fn summary(
    production: &'static str,
    reader: &'static str,
    source: Shape,
    reader_shape: Shape,
    projected_shape: Shape,
    path: &'static str,
    example: &'static str,
) -> FieldContract {
    FieldContract {
        production,
        reader,
        source,
        reader_shape,
        claim: ProjectionClaim { class: ProjectionClass::Summary, path: Some(path), reason: Some("information is reduced" ) },
        projected_shape: Some(projected_shape),
        projected_components: &[],
        example,
    }
}

const fn not_exported(
    production: &'static str,
    reader: &'static str,
    shape: Shape,
    example: &'static str,
) -> FieldContract {
    FieldContract {
        production,
        reader,
        source: shape,
        reader_shape: shape,
        claim: ProjectionClaim { class: ProjectionClass::NotExported, path: None, reason: Some("not carried in transition state") },
        projected_shape: None,
        projected_components: &[],
        example,
    }
}

const fn exact_composite(
    production: &'static str,
    reader: &'static str,
    source: Shape,
    reader_shape: Shape,
    projected_shape: Shape,
    path: &'static str,
    projected_components: &'static [ProjectionComponent],
    example: &'static str,
) -> FieldContract {
    FieldContract {
        production,
        reader,
        source,
        reader_shape,
        claim: ProjectionClaim { class: ProjectionClass::Exact, path: Some(path), reason: None },
        projected_shape: Some(projected_shape),
        projected_components,
        example,
    }
}

const fn summary_composite(
    production: &'static str,
    reader: &'static str,
    source: Shape,
    reader_shape: Shape,
    projected_shape: Shape,
    path: &'static str,
    projected_components: &'static [ProjectionComponent],
    example: &'static str,
) -> FieldContract {
    FieldContract {
        production,
        reader,
        source,
        reader_shape,
        claim: ProjectionClaim { class: ProjectionClass::Summary, path: Some(path), reason: Some("information is reduced") },
        projected_shape: Some(projected_shape),
        projected_components,
        example,
    }
}

const EFFECTIVE_CAL_PROFILE: Shape = Shape::record("CalibrationProfile");
const PROJECTED_PROFILE_ENVELOPE: Shape = Shape::record("CalibrationProfileEnvelope");
const ENGINE_DESCRIPTOR: Shape = Shape::record("EngineDescriptor");
const PROJECTED_ENGINE_DESCRIPTOR: Shape = Shape::record("EngineDescriptorProjection");
const RELEASE_CORE: Shape = Shape::record("ReleaseCore");
const PROJECTED_RELEASE_CORE: Shape = Shape::record("ReleaseCoreProjection");
const PRODUCER: Shape = Shape::record("ProducerIdentity");
const PRODUCER_PROJECTION: Shape = Shape::record("ProducerProjection");
const OVERLAY_COUNTS: Shape = Shape::record("OverlayCounts");
const FEATURE_DIGESTS: Shape = Shape::container(ValueKind::Sequence, ValueKind::Digest, Order::Preserved, "BLAKE3(feature name)")
    .with_element_digest(Identity::CausalFeature);
const PRODUCER_SOURCE_HASH: Shape = Shape::digest(Identity::ProducerCommit).optional();
const TOOLCHAIN_HASH: Shape = Shape::digest(Identity::Toolchain);
const SOURCE_COUNT: Shape = COUNT_ITEMS;
const OVERLAY_COUNT: Shape = COUNT_ITEMS;
const OVERLAY_SOURCE_COUNT: Shape = COUNT_ITEMS;
const EDGE_ID: Shape = Shape::unsigned(16, Unit::ContentId).with_identity(Identity::EdgeId).with_order(Order::DenseIndex);
const LOCATION_INDEX: Shape = Shape::unsigned(16, Unit::ContentId).with_identity(Identity::LocationId).with_order(Order::DenseIndex);
const LOCATION_REFERENCE: Shape = Shape::unsigned(16, Unit::ContentId).with_identity(Identity::LocationId);
const ENCOUNTER_TABLE_ID: Shape = Shape::unsigned(16, Unit::ContentId).with_identity(Identity::EncounterTableId).optional();
const VARIANT_FORMAT: Shape = U32_VARIANT_FORMAT;
const SOURCE_GROUPS: Shape = Shape::container(ValueKind::Sequence, ValueKind::Record, Order::Preserved, "SourceGroup");
const PRODUCER_COMMIT: Shape = TEXT.optional().with_identity(Identity::ProducerCommit);
const TOOLCHAIN: Shape = TEXT.with_identity(Identity::Toolchain);
const FEATURE_NAMES: Shape = Shape::container(ValueKind::Sequence, ValueKind::Text, Order::SortedUnique, "causal feature name");
const FRAME: Shape = Shape::record("pack frame magic and format");
const EFFECTIVE_FLOORS: Shape = Shape::container(ValueKind::Sequence, ValueKind::Unsigned, Order::SortedUnique, "floor number")
    .with_element_unsigned(8, Unit::FloorNumber);

const OVERLAY_COMPONENTS: &[ProjectionComponent] = &[
    ProjectionComponent { path: "build_inputs.overlay_count", shape: OVERLAY_COUNT },
    ProjectionComponent { path: "build_inputs.overlay_source_count", shape: OVERLAY_SOURCE_COUNT },
];
const CALIBRATION_PROFILE_COMPONENTS: &[ProjectionComponent] = &[
    ProjectionComponent { path: "calibration.profile_format", shape: U32_FORMAT },
    ProjectionComponent { path: "calibration.profile_parent_digest", shape: OPTIONAL_DIGEST },
];
const RELEASE_ORIGIN_COMPONENTS: &[ProjectionComponent] = &[
    ProjectionComponent { path: "manifest.origin_class", shape: ORIGIN },
    ProjectionComponent { path: "manifest.recipe_digest", shape: RECIPE_DIGEST },
];
const RELEASE_CORE_COMPONENTS: &[ProjectionComponent] = &[
    ProjectionComponent { path: "manifest.engine", shape: PROJECTED_ENGINE_DESCRIPTOR },
    ProjectionComponent { path: "manifest.entries", shape: ROLE_SEQUENCE },
    ProjectionComponent { path: "manifest.origin_class", shape: ORIGIN },
    ProjectionComponent { path: "manifest.recipe_digest", shape: RECIPE_DIGEST },
];
const FRAME_COMPONENTS: &[ProjectionComponent] = &[
    ProjectionComponent { path: "packs[].magic", shape: TEXT },
    ProjectionComponent { path: "packs[].format", shape: U32_FORMAT },
];

/// The full field-level contract for release rows currently marked `modeled`.
///
/// This table intentionally covers only modeled fields. Parsed-but-unmodeled and omitted
/// rows remain visible in the census report and are not promoted by this audit.
pub const RELEASE_FIELDS: &[FieldContract] = &[
    exact("BuildInputs.calibration_digest", "Aincrad.Content.Inputs.calibration", CALIBRATION_DIGEST, "build_inputs.calibration_digest", "calibration digest is the same 32-byte value"),
    summary("BuildInputs.development_variant", "Aincrad.Content.Inputs.variant", OPTIONAL_VARIANT, OPTIONAL_VARIANT, Shape::new(ValueKind::Presence), "build_inputs.development_variant", "the entire variant becomes a presence bit"),
    exact("BuildInputs.floors", "Aincrad.Content.Inputs.floors", OPT_U8_FLOOR, "build_inputs.floors", "optional floor number preserves u8 width and null"),
    exact("BuildInputs.format", "Aincrad.Content.Inputs.format", U32_FORMAT, "build_inputs.format", "format version remains bounded to u32"),
    summary_composite("BuildInputs.overlays", "Aincrad.Content.Inputs.overlays", OVERLAY_SEQUENCE, OVERLAY_SEQUENCE, OVERLAY_COUNTS, "build_inputs.overlay_count,build_inputs.overlay_source_count", OVERLAY_COMPONENTS, "counts omit overlay names and source identities"),
    exact("BuildInputs.players", "Aincrad.Content.Inputs.players", OPT_U16_POPULATION, "build_inputs.players", "optional population preserves u16 width and null"),
    summary("BuildInputs.producer", "Aincrad.Content.Inputs.producer", PRODUCER, PRODUCER, PRODUCER_PROJECTION, "build_inputs.producer", "source commit and toolchain strings become digests"),
    summary("BuildInputs.sources", "Aincrad.Content.Inputs.sources", SOURCE_SEQUENCE, SOURCE_SEQUENCE, SOURCE_COUNT, "build_inputs.source_count", "source count omits paths and digests"),
    exact("CalibrationProfile.format", "Aincrad.Content.Profile.format", U32_FORMAT, "calibration.profile_format", "profile format preserves u32 range"),
    exact("CalibrationProfile.parent_digest", "Aincrad.Content.Profile.parent", OPTIONAL_DIGEST, "calibration.profile_parent_digest", "optional parent digest preserves identity and absence"),
    exact("CodexPack.world_fingerprint", "Aincrad.Content.Pack.Frame.fingerprint", WORLD_FINGERPRINT, "packs[codex].header_fingerprint", "header fingerprint remains the same world identity"),
    not_exported("DevelopmentVariant.baseline_world_overlays", "Aincrad.Content.Variant.baseline", SOURCE_GROUPS, "variant presence is retained but baseline overlays are not"),
    not_exported("DevelopmentVariant.disabled_subsystems", "Aincrad.Content.Variant.disabled", SUBSYSTEMS, "the seven closed subsystem values are not carried"),
    not_exported("DevelopmentVariant.format", "Aincrad.Content.Variant.format", VARIANT_FORMAT, "variant format is validated before the projection"),
    not_exported("DevelopmentVariant.numeric_override", "Aincrad.Content.Variant.override_", Shape::record("NumericOverride").optional(), "selector and signed decimal are not carried"),
    summary("EdgeDef.from", "Aincrad.Content.Body.Edge.src", LOCATION_REFERENCE, LOCATION_REFERENCE, HASHED_EDGE_ENDPOINTS, "packs[world].extra.edge_endpoints_blake3", "one endpoint is not recoverable from the ordered endpoint hash"),
    summary("EdgeDef.id", "Aincrad.Content.Body.Edge.id", EDGE_ID, EDGE_ID, COUNT_ITEMS, "packs[world].extra.edge_count", "edge count does not preserve dense identifiers"),
    summary("EdgeDef.to", "Aincrad.Content.Body.Edge.dst", LOCATION_REFERENCE, LOCATION_REFERENCE, HASHED_EDGE_ENDPOINTS, "packs[world].extra.edge_endpoints_blake3", "one endpoint is not recoverable from the ordered endpoint hash"),
    exact("EffectiveCalibration.battle_fingerprint", "Aincrad.Content.Calibration.battle", BATTLE_FINGERPRINT, "calibration.battle_fingerprint", "battle identity is preserved as a digest value"),
    summary("EffectiveCalibration.calibration_description", "Aincrad.Content.Calibration.description", TEXT, TEXT, DESCRIPTION_BYTES, "calibration.description_bytes", "UTF-8 byte length does not preserve description text"),
    exact("EffectiveCalibration.calibration_digest", "Aincrad.Content.Calibration.digest", CALIBRATION_DIGEST, "calibration.calibration_digest", "calibration identity remains the same digest value"),
    summary("EffectiveCalibration.calibration_identity_hex", "Aincrad.Content.Calibration.identityHex", Shape::new(ValueKind::Text).with_identity(Identity::Calibration), Shape::new(ValueKind::Text).with_identity(Identity::Calibration), IDENTITY_BYTES, "calibration.identity_bytes", "decoded byte length does not preserve identity bytes"),
    exact("EffectiveCalibration.floors", "Aincrad.Content.Calibration.floors", EFFECTIVE_FLOORS, "calibration.floors", "ordered floor values preserve u8 width and uniqueness"),
    exact("EffectiveCalibration.format", "Aincrad.Content.Calibration.format", U32_FORMAT, "calibration.format", "effective calibration format preserves u32 range"),
    exact("EffectiveCalibration.players", "Aincrad.Content.Calibration.players", U16_POPULATION, "calibration.players", "calibration population preserves u16 range"),
    summary_composite("EffectiveCalibration.profile", "Aincrad.Content.Calibration.profile", EFFECTIVE_CAL_PROFILE, EFFECTIVE_CAL_PROFILE, PROJECTED_PROFILE_ENVELOPE, "calibration.profile_format,calibration.profile_parent_digest", CALIBRATION_PROFILE_COMPONENTS, "controls are omitted while format and parent remain"),
    exact("EffectiveCalibration.profile_digest", "Aincrad.Content.Calibration.profileDigest", PROFILE_DIGEST, "calibration.profile_digest", "profile digest value is preserved"),
    exact("EffectiveCalibration.world_fingerprint", "Aincrad.Content.Calibration.world", WORLD_FINGERPRINT, "calibration.world_fingerprint", "world identity is preserved as a digest value"),
    exact("EngineDescriptor.engine_contract_version", "Aincrad.Content.Engine.contract", U32_CONTRACT, "manifest.engine.contract", "engine contract preserves u32 range"),
    summary("EngineDescriptor.required_causal_features", "Aincrad.Content.Engine.features", FEATURE_NAMES, FEATURE_NAMES, FEATURE_DIGESTS, "manifest.engine.required_causal_features", "each name is hashed; the output does not retain feature names"),
    exact("EngineDescriptor.semantics_source_id", "Aincrad.Content.Engine.semantics", SEMANTICS_ID, "manifest.engine.semantics_source_id", "engine semantics identity remains the same digest value"),
    not_exported("EngineDescriptor.supported_time_contract", "Aincrad.Content.Engine.time", TEXT, "the fixed time contract is validated but omitted from transition state"),
    not_exported("LocationDef.encounter_table", "Aincrad.Content.Body.Loc.table", ENCOUNTER_TABLE_ID, "the table reference is decoded but the target table is not"),
    summary("LocationDef.id", "Aincrad.Content.Body.Loc.id", LOCATION_INDEX, LOCATION_INDEX, COUNT_ITEMS, "packs[world].extra.location_count", "location count does not preserve individual ids"),
    not_exported("LocationDef.level_max", "Aincrad.Content.Body.Loc.levelMax", U16_LEVEL, "the independent reader validates the bound but transition state omits it"),
    not_exported("LocationDef.level_min", "Aincrad.Content.Body.Loc.levelMin", U16_LEVEL, "the independent reader validates the bound but transition state omits it"),
    not_exported("NumericOverride.canonical_selector", "Aincrad.Content.Override.selector", TEXT, "the validated selector is not carried beyond variant presence"),
    not_exported("NumericOverride.value_decimal", "Aincrad.Content.Override.value", Shape { kind: ValueKind::SignedDecimal, bits: Some(64), unit: Unit::None, identity: Identity::None, order: Order::None, variants: VariantSet::None, optional: false, element: None, element_bits: None, element_unit: Unit::None, element_identity: Identity::None, element_variants: VariantSet::None, generation: None, detail: "canonical signed decimal" }, "the validated signed i64 text is not carried beyond variant presence"),
    exact("PayloadEntry.blake3", "Aincrad.Content.Entry.digest", PAYLOAD_DIGEST, "manifest.entries[].blake3", "payload digest value is exact; it does not prove the payload contents"),
    exact("PayloadEntry.format_version", "Aincrad.Content.Entry.format", U32_FORMAT, "manifest.entries[].format_version", "pack format preserves u32 range"),
    exact("PayloadEntry.length_decimal", "Aincrad.Content.Entry.length", LENGTH_TEXT, "manifest.entries[].length", "canonical decimal bytes length stays text and within u64"),
    exact("PayloadEntry.path", "Aincrad.Content.Entry.path", TEXT, "manifest.entries[].path", "fixed payload filename is preserved"),
    exact("PayloadEntry.role", "Aincrad.Content.Entry.role", ROLE, "manifest.entries[].role", "all eight roles keep their closed names and identity order"),
    exact("ProducerIdentity.dirty", "Aincrad.Content.Producer.dirty", BOOL, "build_inputs.producer.dirty", "dirty status is preserved"),
    exact("ProducerIdentity.producer_source_id", "Aincrad.Content.Producer.producer", PRODUCER_ID, "build_inputs.producer.producer_source_id", "producer identity remains a digest"),
    exact("ProducerIdentity.semantics_source_id", "Aincrad.Content.Producer.semantics", SEMANTICS_ID, "build_inputs.producer.semantics_source_id", "semantics identity remains a digest"),
    summary("ProducerIdentity.source_commit", "Aincrad.Content.Producer.commit", PRODUCER_COMMIT, PRODUCER_COMMIT, PRODUCER_SOURCE_HASH, "build_inputs.producer.source_commit_blake3", "source commit text is reduced to an optional digest"),
    summary("ProducerIdentity.toolchain", "Aincrad.Content.Producer.toolchain", TOOLCHAIN, TOOLCHAIN, TOOLCHAIN_HASH, "build_inputs.producer.toolchain_blake3", "toolchain text is reduced to a digest"),
    summary("ReleaseCore.engine_requirement", "Aincrad.Content.Manifest.engine", ENGINE_DESCRIPTOR, ENGINE_DESCRIPTOR, PROJECTED_ENGINE_DESCRIPTOR, "manifest.engine", "time contract is omitted and feature names are hashed"),
    exact("ReleaseCore.entries", "Aincrad.Content.Manifest.entries", ROLE_SEQUENCE, "manifest.entries", "entry values and role order are preserved"),
    exact_composite("ReleaseCore.origin", "Aincrad.Content.Manifest.recipe", Shape::record("ReleaseOrigin"), Shape::record("ReleaseOrigin"), Shape::record("ReleaseOriginProjection"), "manifest.origin_class,manifest.recipe_digest", RELEASE_ORIGIN_COMPONENTS, "closed authored class and recipe digest are preserved"),
    summary_composite("ReleaseManifest.core", "Aincrad.Content.Manifest.{engine,recipe,entries}", RELEASE_CORE, RELEASE_CORE, PROJECTED_RELEASE_CORE, "manifest.engine,manifest.entries,manifest.origin_class,manifest.recipe_digest", RELEASE_CORE_COMPONENTS, "the core view omits time contract and hashes feature names"),
    exact("ReleaseManifest.release_format", "Aincrad.Content.Manifest.format", U32_FORMAT, "manifest.release_format", "release format preserves u32 range"),
    exact("ReleaseManifest.release_id", "Aincrad.Content.Manifest.id", RELEASE_ID, "manifest.release_id", "release identity is the same digest value"),
    exact("ReleaseOrigin.class", "Aincrad.Content.decodeManifest (class closed to authored)", ORIGIN, "manifest.origin_class", "the one authored variant is represented by its closed token"),
    exact("ReleaseOrigin.recipe_digest", "Aincrad.Content.Manifest.recipe", RECIPE_DIGEST, "manifest.recipe_digest", "recipe identity remains the same digest value"),
    not_exported("SourceGroup.name", "Aincrad.Content.Group.name", TEXT, "group names are absent; only group counts remain"),
    not_exported("SourceGroup.sources", "Aincrad.Content.Group.sources", SOURCE_SEQUENCE, "group sources are absent; only aggregate counts remain"),
    not_exported("SourceInput.blake3", "Aincrad.Content.Source.digest", SOURCE_DIGEST, "source digest values are absent; only source counts remain"),
    not_exported("SourceInput.path", "Aincrad.Content.Source.path", TEXT, "source paths are absent; only source counts remain"),
    exact("StoryPack.world_fingerprint", "Aincrad.Content.Pack.Frame.fingerprint", WORLD_FINGERPRINT, "packs[story].header_fingerprint", "story frame preserves its world fingerprint"),
    exact("TellingPack.world_fingerprint", "Aincrad.Content.Pack.Frame.fingerprint", WORLD_FINGERPRINT, "packs[telling].header_fingerprint", "telling frame preserves its world fingerprint"),
    exact_composite("pack-frame.magic+format", "Aincrad.Content.Pack.headerError / Pack.Frame (magic, format)", FRAME, FRAME, FRAME, "packs[].magic,packs[].format", FRAME_COMPONENTS, "six frame magics and u32 formats are projected; bodies are not"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CensusStatus {
    Modeled,
    ParsedUnmodeled,
    Omitted,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CensusField {
    pub production: String,
    pub spec: Option<String>,
    pub status: CensusStatus,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionObservation {
    pub path: String,
    /// `None` means the output path was observed, but no independent evidence
    /// establishes its semantic shape, unit, identity, or ordering.
    pub shape: Option<Shape>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumEvidence {
    pub set: VariantSet,
    pub source_variants: Vec<String>,
    pub reader_variants: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Finding {
    CensusDrift { expected: usize, observed: usize },
    ModeledCountDrift { expected: usize, observed: usize },
    ParsedUnmodeledCountDrift { expected: usize, observed: usize },
    OmittedCountDrift { expected: usize, observed: usize },
    UnsupportedCountDrift { expected: usize, observed: usize },
    SafetyCensusDrift { expected: usize, observed: usize },
    MissingContract { field: String },
    StaleContract { field: String },
    DuplicateCensusField { field: String },
    ReaderFieldMismatch { field: String, expected: String, observed: Option<String> },
    MissingProjection { field: String },
    FalseProjectionClaim { field: String, expected: ProjectionClass, observed: ProjectionClass },
    ProjectionPathMismatch { field: String, expected: Option<String>, observed: Option<String> },
    MismatchedSummary { field: String, detail: String },
    ShapeMismatch { field: String, side: &'static str, expected: Shape, observed: Shape },
    VariantSetMismatch { set: VariantSet, missing_source: Vec<String>, extra_source: Vec<String>, missing_reader: Vec<String>, extra_reader: Vec<String> },
    VariantOrderMismatch { set: VariantSet, side: &'static str, expected: Vec<String>, observed: Vec<String> },
    MissingVariantEvidence { set: VariantSet },
    UnexpectedProjection { field: String },
    DuplicateProjection { field: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FieldExample {
    pub field: &'static str,
    pub class: ProjectionClass,
    pub source: Shape,
    pub reader: Shape,
    pub projection: Option<Shape>,
    pub path: Option<&'static str>,
    pub note: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckReport {
    pub census_rows: usize,
    pub modeled_rows: usize,
    pub safety_rows: usize,
    pub safety_parsed_unmodeled_rows: usize,
    pub safety_omitted_rows: usize,
    pub parsed_unmodeled_rows: usize,
    pub omitted_rows: usize,
    pub unsupported_rows: usize,
    pub mapped_modeled_rows: usize,
    pub findings: Vec<Finding>,
    pub examples: Vec<FieldExample>,
}

impl CheckReport {
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }
}

/// Compare normalized value domains, including widths, units, identities, ordering and
/// generation. This is also useful for synthetic profiles that carry generation tags.
pub fn compare_shape(field: &str, side: &'static str, expected: Shape, observed: Shape) -> Option<Finding> {
    (expected != observed).then(|| Finding::ShapeMismatch {
        field: field.to_owned(),
        side,
        expected,
        observed,
    })
}

fn projection_components(contract: &FieldContract) -> Vec<ProjectionComponent> {
    if !contract.projected_components.is_empty() {
        return contract.projected_components.to_vec();
    }
    let (Some(path), Some(shape)) = (contract.claim.path, contract.projected_shape) else {
        return Vec::new();
    };
    path.split(',').map(|path| ProjectionComponent { path, shape }).collect()
}

/// Validate census coverage, the production map snapshot, projected path shapes, and
/// the source/reader value domains. `None` for observations means that evidence was not
/// collected; an observed path with no shape proves presence only, not semantic shape.
pub fn check(
    census: &[CensusField],
    observed_claims: &[(String, Option<ProjectionClaim>)],
    observed_paths: Option<&[ProjectionObservation]>,
    enum_evidence: Option<&[EnumEvidence]>,
) -> CheckReport {
    let mut report = CheckReport {
        census_rows: census.len(),
        modeled_rows: census.iter().filter(|field| field.status == CensusStatus::Modeled).count(),
        safety_rows: 0,
        safety_parsed_unmodeled_rows: 0,
        safety_omitted_rows: 0,
        parsed_unmodeled_rows: census.iter().filter(|field| field.status == CensusStatus::ParsedUnmodeled).count(),
        omitted_rows: census.iter().filter(|field| field.status == CensusStatus::Omitted).count(),
        unsupported_rows: census.iter().filter(|field| field.status == CensusStatus::Unsupported).count(),
        mapped_modeled_rows: 0,
        findings: Vec::new(),
        examples: RELEASE_FIELDS.iter().map(|field| FieldExample {
            field: field.production,
            class: field.claim.class,
            source: field.source,
            reader: field.reader_shape,
            projection: field.projected_shape,
            path: field.claim.path,
            note: field.example,
        }).collect(),
    };

    if report.census_rows != 6_490 {
        report.findings.push(Finding::CensusDrift { expected: 6_490, observed: report.census_rows });
    }
    let mut seen_census: Vec<&str> = Vec::new();
    for field in census {
        if seen_census.contains(&field.production.as_str()) {
            report.findings.push(Finding::DuplicateCensusField { field: field.production.clone() });
        }
        seen_census.push(field.production.as_str());
    }
    if report.modeled_rows != 63 {
        report.findings.push(Finding::ModeledCountDrift { expected: 63, observed: report.modeled_rows });
    }
    if report.parsed_unmodeled_rows != 6_003 {
        report.findings.push(Finding::ParsedUnmodeledCountDrift { expected: 6_003, observed: report.parsed_unmodeled_rows });
    }
    if report.omitted_rows != 424 {
        report.findings.push(Finding::OmittedCountDrift { expected: 424, observed: report.omitted_rows });
    }
    if report.unsupported_rows != 0 {
        report.findings.push(Finding::UnsupportedCountDrift { expected: 0, observed: report.unsupported_rows });
    }
    for field in census.iter().filter(|field| field.reason.contains("safety:")) {
        report.safety_rows += 1;
        match field.status {
            CensusStatus::ParsedUnmodeled => report.safety_parsed_unmodeled_rows += 1,
            CensusStatus::Omitted => report.safety_omitted_rows += 1,
            _ => {}
        }
    }
    if report.safety_rows != 2_748 {
        report.findings.push(Finding::SafetyCensusDrift { expected: 2_748, observed: report.safety_rows });
    }
    if report.safety_parsed_unmodeled_rows != 2_747 {
        report.findings.push(Finding::SafetyCensusDrift { expected: 2_747, observed: report.safety_parsed_unmodeled_rows });
    }
    if report.safety_omitted_rows != 1 {
        report.findings.push(Finding::SafetyCensusDrift { expected: 1, observed: report.safety_omitted_rows });
    }

    for contract in RELEASE_FIELDS {
        let matching = census.iter().find(|field| field.production == contract.production);
        match matching {
            None => report.findings.push(Finding::MissingContract { field: contract.production.to_owned() }),
            Some(field) if field.status != CensusStatus::Modeled => {
                report.findings.push(Finding::StaleContract { field: contract.production.to_owned() });
            }
            Some(field) if field.spec.as_deref() != Some(contract.reader) => {
                report.findings.push(Finding::ReaderFieldMismatch {
                    field: contract.production.to_owned(),
                    expected: contract.reader.to_owned(),
                    observed: field.spec.clone(),
                });
            }
            Some(_) => {}
        }

        let observed = observed_claims.iter().find(|(field, _)| field == contract.production).and_then(|(_, claim)| *claim);
        let Some(observed) = observed else {
            report.findings.push(Finding::MissingProjection { field: contract.production.to_owned() });
            continue;
        };
        report.mapped_modeled_rows += 1;
        if observed.class != contract.claim.class {
            match (contract.claim.class, observed.class) {
                (ProjectionClass::Summary, ProjectionClass::Exact) => report.findings.push(Finding::FalseProjectionClaim {
                    field: contract.production.to_owned(), expected: ProjectionClass::Summary, observed: ProjectionClass::Exact,
                }),
                (ProjectionClass::NotExported, ProjectionClass::Exact | ProjectionClass::Summary) => report.findings.push(Finding::FalseProjectionClaim {
                    field: contract.production.to_owned(), expected: ProjectionClass::NotExported, observed: observed.class,
                }),
                (expected, actual) => report.findings.push(Finding::FalseProjectionClaim {
                    field: contract.production.to_owned(), expected, observed: actual,
                }),
            }
        }
        if observed.path != contract.claim.path {
            report.findings.push(Finding::ProjectionPathMismatch {
                field: contract.production.to_owned(), expected: contract.claim.path.map(str::to_owned), observed: observed.path.map(str::to_owned),
            });
        }
        if let Some(finding) = compare_shape(contract.production, "reader", contract.source, contract.reader_shape) {
            report.findings.push(finding);
        }
        match contract.claim.class {
            ProjectionClass::Exact => {
                if contract.projected_components.is_empty()
                    && contract.projected_shape != Some(contract.source)
                {
                    report.findings.push(Finding::ShapeMismatch {
                        field: contract.production.to_owned(),
                        side: "projection",
                        expected: contract.source,
                        observed: contract.projected_shape.unwrap_or_else(|| Shape::new(ValueKind::JsonTree)),
                    });
                }
                if let Some(observed_paths) = observed_paths {
                    for component in projection_components(contract) {
                        if let Some(observed_path) = observed_paths.iter().find(|observed| observed.path == component.path) {
                            if let Some(observed_shape) = observed_path.shape {
                                if let Some(finding) = compare_shape(contract.production, "observed projection", component.shape, observed_shape) {
                                    report.findings.push(finding);
                                }
                            }
                        } else {
                            report.findings.push(Finding::MissingProjection {
                                field: format!("{} at {}", contract.production, component.path),
                            });
                        }
                    }
                }
            }
            ProjectionClass::Summary => {
                let Some(shape) = contract.projected_shape else {
                    report.findings.push(Finding::MismatchedSummary { field: contract.production.to_owned(), detail: "summary has no output shape".to_owned() });
                    continue;
                };
                if shape == contract.source {
                    report.findings.push(Finding::MismatchedSummary { field: contract.production.to_owned(), detail: "summary shape preserves the full source shape".to_owned() });
                }
                if observed.reason.is_none_or(str::is_empty) {
                    report.findings.push(Finding::MismatchedSummary { field: contract.production.to_owned(), detail: "summary has no loss reason".to_owned() });
                }
                if let Some(observed_paths) = observed_paths {
                    for component in projection_components(contract) {
                        if let Some(observed_path) = observed_paths.iter().find(|observed| observed.path == component.path) {
                            if let Some(observed_shape) = observed_path.shape {
                                if compare_shape(contract.production, "observed summary", component.shape, observed_shape).is_some() {
                                    report.findings.push(Finding::MismatchedSummary {
                                        field: contract.production.to_owned(),
                                        detail: format!("{} has {:?}, expected {:?}", component.path, observed_shape, component.shape),
                                    });
                                }
                            }
                        } else {
                            report.findings.push(Finding::MissingProjection {
                                field: format!("{} at {}", contract.production, component.path),
                            });
                        }
                    }
                }
            }
            ProjectionClass::NotExported => {
                if contract.claim.path.is_some() || contract.projected_shape.is_some() || !contract.projected_components.is_empty() {
                    report.findings.push(Finding::FalseProjectionClaim {
                        field: contract.production.to_owned(), expected: ProjectionClass::NotExported, observed: ProjectionClass::NotExported,
                    });
                }
                if observed.reason.is_none_or(str::is_empty) {
                    report.findings.push(Finding::MismatchedSummary { field: contract.production.to_owned(), detail: "omission has no reason".to_owned() });
                }
            }
        }
    }

    for field in census.iter().filter(|field| field.status == CensusStatus::Modeled) {
        if !RELEASE_FIELDS.iter().any(|contract| contract.production == field.production) {
            report.findings.push(Finding::MissingContract { field: field.production.clone() });
        }
    }

    let mut seen_claims: Vec<&str> = Vec::new();
    for (field, _) in observed_claims.iter().filter(|(_, claim)| claim.is_some()) {
        if !RELEASE_FIELDS.iter().any(|contract| contract.production == field) {
            report.findings.push(Finding::UnexpectedProjection { field: field.clone() });
        }
        if seen_claims.contains(&field.as_str()) {
            report.findings.push(Finding::DuplicateProjection { field: field.clone() });
        }
        seen_claims.push(field);
    }

    if let Some(enum_evidence) = enum_evidence {
        for set in [VariantSet::PayloadRole, VariantSet::OriginClass, VariantSet::Subsystem] {
            let matching: Vec<&EnumEvidence> = enum_evidence.iter().filter(|evidence| evidence.set == set).collect();
            if matching.is_empty() {
                report.findings.push(Finding::MissingVariantEvidence { set });
                continue;
            }
            if matching.len() > 1 {
                report.findings.push(Finding::VariantSetMismatch {
                    set,
                    missing_source: Vec::new(),
                    extra_source: vec!["duplicate evidence".to_owned()],
                    missing_reader: Vec::new(),
                    extra_reader: Vec::new(),
                });
                continue;
            }
            let evidence = matching[0];
            let Some(expected) = expected_variants(set) else { continue };
            let (missing_source, extra_source) = diff_variants(expected, &evidence.source_variants);
            let (missing_reader, extra_reader) = diff_variants(expected, &evidence.reader_variants);
            if !missing_source.is_empty() || !extra_source.is_empty() || !missing_reader.is_empty() || !extra_reader.is_empty() {
                report.findings.push(Finding::VariantSetMismatch { set, missing_source, extra_source, missing_reader, extra_reader });
            }
            for (side, observed) in [("source", &evidence.source_variants), ("reader", &evidence.reader_variants)] {
                if expected != observed {
                    report.findings.push(Finding::VariantOrderMismatch {
                        set,
                        side,
                        expected: expected.iter().map(|token| (*token).to_owned()).collect(),
                        observed: observed.clone(),
                    });
                }
            }
        }
    }

    report
}

/// Compile-time references to every production field named by this profile. A missing
/// field or a changed Rust width stops compilation with the checker.
pub fn assert_production_field_types(release: &a2_release::InspectedRelease) {
    fn assert_digest_width(digest: &a2_release::Digest) {
        let _: &[u8; 32] = digest.bytes();
    }

    let inputs = release.build_inputs();
    let _: &u32 = &inputs.format;
    let _: &Vec<a2_release::SourceInput> = &inputs.sources;
    let _: &Vec<a2_release::SourceGroup> = &inputs.overlays;
    let _: &a2_release::Digest = &inputs.calibration_digest;
    assert_digest_width(&inputs.calibration_digest);
    let _: &Option<u16> = &inputs.players;
    let _: &Option<u8> = &inputs.floors;
    let _: &Option<a2_release::DevelopmentVariant> = &inputs.development_variant;
    let _: &a2_release::ProducerIdentity = &inputs.producer;
    let _: &a2_release::Digest = &inputs.producer.semantics_source_id;
    let _: &a2_release::Digest = &inputs.producer.producer_source_id;
    assert_digest_width(&inputs.producer.semantics_source_id);
    assert_digest_width(&inputs.producer.producer_source_id);
    let _: &Option<String> = &inputs.producer.source_commit;
    let _: &bool = &inputs.producer.dirty;
    let _: &String = &inputs.producer.toolchain;
    if let Some(group) = inputs.overlays.first() {
        let _: &String = &group.name;
        let _: &Vec<a2_release::SourceInput> = &group.sources;
    }
    if let Some(source) = inputs.sources.first() {
        let _: &String = &source.path;
        let _: &a2_release::Digest = &source.blake3;
        assert_digest_width(&source.blake3);
    }
    if let Some(variant) = inputs.development_variant.as_ref() {
        let _: &u32 = &variant.format;
        let _: &Vec<a2_release::SourceGroup> = &variant.baseline_world_overlays;
        let _: &Option<a2_release::NumericOverride> = &variant.numeric_override;
        let _: &Vec<a2_release::Subsystem> = &variant.disabled_subsystems;
            let _: &Vec<a2_release::SourceGroup> = &variant.baseline_world_overlays;
        if let Some(override_) = variant.numeric_override.as_ref() {
            let _: &String = &override_.canonical_selector;
            let _: &String = &override_.value_decimal;
        }
    }

    let manifest = release.manifest();
    let _: &u32 = &manifest.release_format;
    let _: &a2_release::Digest = &manifest.release_id;
    assert_digest_width(&manifest.release_id);
    let _: &a2_release::EngineDescriptor = &manifest.core.engine_requirement;
    let _: &a2_release::ReleaseOrigin = &manifest.core.origin;
    let _: &Vec<a2_release::PayloadEntry> = &manifest.core.entries;
    let _: &u32 = &manifest.core.engine_requirement.engine_contract_version;
    let _: &a2_release::Digest = &manifest.core.engine_requirement.semantics_source_id;
    assert_digest_width(&manifest.core.engine_requirement.semantics_source_id);
    let _: &Vec<String> = &manifest.core.engine_requirement.required_causal_features;
    let _: &String = &manifest.core.engine_requirement.supported_time_contract;
    let _: &a2_release::OriginClass = &manifest.core.origin.class;
    let _: &a2_release::Digest = &manifest.core.origin.recipe_digest;
    assert_digest_width(&manifest.core.origin.recipe_digest);
    if let Some(entry) = manifest.core.entries.first() {
        let _: &a2_release::PayloadRole = &entry.role;
        let _: &String = &entry.path;
        let _: &String = &entry.length_decimal;
        let _: &a2_release::Digest = &entry.blake3;
        let _: &u32 = &entry.format_version;
        assert_digest_width(&entry.blake3);
    }

    let calibration = release.effective_calibration();
    let _: &u32 = &calibration.format;
    let _: &a2_release::Digest = &calibration.calibration_digest;
    assert_digest_width(&calibration.calibration_digest);
    let _: &String = &calibration.calibration_identity_hex;
    let _: &String = &calibration.calibration_description;
    let _: &a2_base::calibration::profile::CalibrationProfile = &calibration.profile;
    let _: &a2_release::Digest = &calibration.profile_digest;
    let _: &a2_release::Digest = &calibration.world_fingerprint;
    let _: &a2_release::Digest = &calibration.battle_fingerprint;
    assert_digest_width(&calibration.profile_digest);
    assert_digest_width(&calibration.world_fingerprint);
    assert_digest_width(&calibration.battle_fingerprint);
    let _: &u16 = &calibration.players;
    let _: &Vec<u8> = &calibration.floors;
    let _: &u32 = &calibration.profile.format;
    let _: &Option<String> = &calibration.profile.parent_digest;

    let content = release.packs().content();
    if let Some(location) = content.locations.first() {
        let _: &a2_base::ids::LocationId = &location.id;
        let _: &u16 = &location.id.0;
        let _: &u16 = &location.level_min;
        let _: &u16 = &location.level_max;
        let _: &Option<a2_base::ids::EncounterTableId> = &location.encounter_table;
        if let Some(table) = location.encounter_table {
            let _: u16 = table.0;
        }
    }
    if let Some(edge) = content.edges.first() {
        let _: &a2_base::ids::EdgeId = &edge.id;
        let _: &u16 = &edge.id.0;
        let _: &a2_base::ids::LocationId = &edge.from;
        let _: &a2_base::ids::LocationId = &edge.to;
        let _: &u16 = &edge.from.0;
        let _: &u16 = &edge.to.0;
    }
    for role in a2_release::PayloadRole::ALL {
        let _: &[u8] = release.payload_bytes(role);
    }
    let _: &[u8; 32] = &release.packs().story().world_fingerprint;
    let _: &[u8; 32] = &release.packs().codex().world_fingerprint;
    let _: &[u8; 32] = &release.packs().telling().world_fingerprint;
}

/// The production enum matches are exhaustive so adding a Rust variant requires updating
/// this cross-reader roster before the checker can compile again.
pub fn production_enum_variants(set: VariantSet) -> Vec<String> {
    match set {
        VariantSet::None => Vec::new(),
        VariantSet::PayloadRole => a2_release::PayloadRole::ALL.into_iter().map(payload_role_token).map(str::to_owned).collect(),
        VariantSet::OriginClass => vec![origin_class_token(a2_release::OriginClass::Authored).to_owned()],
        VariantSet::Subsystem => a2_release::Subsystem::ALL.into_iter().map(subsystem_token).map(str::to_owned).collect(),
    }
}

fn payload_role_token(role: a2_release::PayloadRole) -> &'static str {
    use a2_release::PayloadRole as R;
    match role {
        R::BuildInputs => "build-inputs",
        R::EffectiveCalibration => "effective-calibration",
        R::World => "world",
        R::Battle => "battle",
        R::Narration => "narration",
        R::Story => "story",
        R::Codex => "codex",
        R::Telling => "telling",
    }
}

fn origin_class_token(class: a2_release::OriginClass) -> &'static str {
    match class {
        a2_release::OriginClass::Authored => "authored",
    }
}

fn subsystem_token(system: a2_release::Subsystem) -> &'static str {
    use a2_release::Subsystem as S;
    match system {
        S::Eating => "eating",
        S::Leisure => "leisure",
        S::Medicine => "medicine",
        S::Shelf => "shelf",
        S::Styles => "styles",
        S::Cast => "cast",
        S::Gossip => "gossip",
    }
}

fn expected_variants(set: VariantSet) -> Option<&'static [&'static str]> {
    match set {
        VariantSet::None => None,
        VariantSet::PayloadRole => Some(&["build-inputs", "effective-calibration", "world", "battle", "narration", "story", "codex", "telling"]),
        VariantSet::OriginClass => Some(&["authored"]),
        VariantSet::Subsystem => Some(&["eating", "leisure", "medicine", "shelf", "styles", "cast", "gossip"]),
    }
}

fn diff_variants(expected: &[&str], observed: &[String]) -> (Vec<String>, Vec<String>) {
    let missing = expected.iter().filter(|value| !observed.iter().any(|candidate| candidate == **value)).map(|value| (*value).to_owned()).collect();
    let extra = observed.iter().filter(|value| !expected.iter().any(|candidate| value == candidate)).cloned().collect();
    (missing, extra)
}
