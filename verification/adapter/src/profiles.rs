//! Semantic profiles named on the wire. A profile identifier that is not listed here is
//! refused, never defaulted. The Lean list is `Aincrad/Semantics/Profile.lean`; both lists
//! change together, with a fixture for the new identifier.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    ReferenceV1,
}

impl Profile {
    pub const fn id(self) -> &'static str {
        match self {
            Self::ReferenceV1 => "reference-v1",
        }
    }

    pub fn of_id(s: &str) -> Option<Self> {
        match s {
            "reference-v1" => Some(Self::ReferenceV1),
            _ => None,
        }
    }
}
