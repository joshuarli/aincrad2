use crate::{Digest, EngineDescriptor, PayloadRole};

#[derive(Debug)]
pub enum ReleaseError {
    UnsupportedReleaseFormat { observed: u32 },
    UnsupportedDevelopmentVariantFormat { observed: u32 },
    InvalidManifest { message: String },
    InvalidJson { payload: String, message: String },
    DuplicateField { payload: String, field: String },
    DuplicateRole { role: PayloadRole },
    MissingPayload { role: PayloadRole },
    UnsafePath { path: String },
    UnexpectedPayload { path: String },
    InputLimitExceeded { role: Option<PayloadRole>, limit: u64 },
    LengthMismatch { role: PayloadRole, expected: u64, observed: u64 },
    DigestMismatch { role: PayloadRole, expected: Digest, observed: Digest },
    ReleaseIdentityMismatch { expected: Digest, observed: Digest },
    UnsupportedPackFormat { role: PayloadRole, expected: u32, observed: u32 },
    PackDecode { role: PayloadRole, message: String },
    TrailingPackData { role: PayloadRole, remaining: usize },
    DecodeLimitExceeded { role: PayloadRole, failure: a2_base::decode::LimitExceeded },
    PackLinkMismatch { message: String },
    InvalidRuntimeContent { role: Option<PayloadRole>, message: String },
    EngineMismatch { expected: EngineDescriptor, observed: EngineDescriptor },
    Io { path: String, source: std::io::Error },
}
impl core::fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnsupportedReleaseFormat { observed } => write!(f, "release format {observed} is unsupported"),
            Self::UnsupportedDevelopmentVariantFormat { observed } => write!(f, "development variant format {observed} is unsupported"),
            Self::InvalidManifest { message } => write!(f, "invalid release manifest: {message}"),
            Self::InvalidJson { payload, message } => write!(f, "invalid {payload}: {message}"),
            Self::DuplicateField { payload, field } => write!(f, "duplicate field {field:?} in {payload}"),
            Self::DuplicateRole { role } => write!(f, "duplicate payload role {role:?}"),
            Self::MissingPayload { role } => write!(f, "missing payload {}", role.filename()),
            Self::UnsafePath { path } => write!(f, "unsafe release path {path:?}"),
            Self::UnexpectedPayload { path } => write!(f, "undeclared release payload {path:?}"),
            Self::InputLimitExceeded { role, limit } => write!(f, "release input {role:?} exceeds byte limit {limit}"),
            Self::LengthMismatch { role, expected, observed } => write!(f, "{} length {observed}, expected {expected}", role.filename()),
            Self::DigestMismatch { role, expected, observed } => write!(f, "{} digest {observed}, expected {expected}", role.filename()),
            Self::ReleaseIdentityMismatch { expected, observed } => write!(f, "release core identity {observed}, expected {expected}"),
            Self::UnsupportedPackFormat { role, expected, observed } => write!(f, "{} format {observed}, expected {expected}", role.filename()),
            Self::PackDecode { role, message } => write!(f, "{} decode: {message}", role.filename()),
            Self::TrailingPackData { role, remaining } => write!(f, "{} has {remaining} trailing encoded bytes", role.filename()),
            Self::DecodeLimitExceeded { role, failure } => write!(f, "{} exceeds decode limit: {failure}", role.filename()),
            Self::PackLinkMismatch { message } => write!(f, "release pack linkage: {message}"),
            Self::InvalidRuntimeContent { role, message } => write!(f, "invalid runtime content {role:?}: {message}"),
            Self::EngineMismatch { expected, observed } => write!(f, "release engine mismatch: required source {} contract {} features {:?} time {:?}; host source {} contract {} features {:?} time {:?}", expected.semantics_source_id, expected.engine_contract_version, expected.required_causal_features, expected.supported_time_contract, observed.semantics_source_id, observed.engine_contract_version, observed.required_causal_features, observed.supported_time_contract),
            Self::Io { path, source } => write!(f, "release I/O at {path:?}: {source}"),
        }
    }
}
impl std::error::Error for ReleaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { Self::Io { source, .. } => Some(source), _ => None }
    }
}
pub(crate) fn io(path: &std::path::Path, source: std::io::Error) -> ReleaseError { ReleaseError::Io { path: path.display().to_string(), source } }
