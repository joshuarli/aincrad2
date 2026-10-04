//! The compiled content pack.
//!
//! Cardinal (`a2-cardinal`) compiles KDL into a [`Content`]; the simulation only
//! ever loads packs. Tables are indexed by content ID. The pack's fingerprint
//! is part of every run's identity (`docs/mvp/content-cardinal.md`).
//!
//! M0: only the pack envelope exists. Tables are added in M1.
#![deny(clippy::float_arithmetic)]

use serde::{Deserialize, Serialize};

/// Version of the pack binary format. Bump on any layout change.
pub const PACK_FORMAT: u32 = 1;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: String,
    pub blake3: [u8; 32],
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PackMeta {
    pub name: String,
    pub format: u32,
    pub sources: Vec<SourceFile>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Content {
    pub meta: PackMeta,
}

/// Every pack starts with `MAGIC` followed by `PACK_FORMAT` as little-endian
/// `u32`, checked before any decoding so a layout change is a clear error.
pub const MAGIC: [u8; 4] = *b"A2PK";

#[derive(Debug)]
pub enum LoadError {
    NotAPack,
    Format { found: u32, expected: u32 },
    Decode(postcard::Error),
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LoadError::NotAPack => write!(f, "not an aincrad2 content pack (bad magic)"),
            LoadError::Decode(e) => write!(f, "content pack decode error: {e}"),
            LoadError::Format { found, expected } => {
                write!(f, "content pack format {found}, expected {expected}")
            }
        }
    }
}

impl Content {
    /// An empty pack, for kernel tests that need no content.
    pub fn empty(name: &str) -> Content {
        Content {
            meta: PackMeta {
                name: name.into(),
                format: PACK_FORMAT,
                sources: Vec::new(),
            },
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::from(MAGIC);
        out.extend_from_slice(&PACK_FORMAT.to_le_bytes());
        postcard::to_extend(self, out).expect("content pack serialization cannot fail")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Content, LoadError> {
        let (magic, rest) = bytes.split_at_checked(4).ok_or(LoadError::NotAPack)?;
        if magic != MAGIC {
            return Err(LoadError::NotAPack);
        }
        let (format, body) = rest.split_at_checked(4).ok_or(LoadError::NotAPack)?;
        let found = u32::from_le_bytes(format.try_into().expect("4 bytes"));
        if found != PACK_FORMAT {
            return Err(LoadError::Format {
                found,
                expected: PACK_FORMAT,
            });
        }
        let c: Content = postcard::from_bytes(body).map_err(LoadError::Decode)?;
        if c.meta.format != PACK_FORMAT {
            return Err(LoadError::Format {
                found: c.meta.format,
                expected: PACK_FORMAT,
            });
        }
        Ok(c)
    }

    /// blake3 of the serialized pack.
    pub fn fingerprint(&self) -> [u8; 32] {
        *blake3::hash(&self.to_bytes()).as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_fingerprint_are_stable() {
        let c = Content::empty("test");
        let back = Content::from_bytes(&c.to_bytes()).unwrap();
        assert_eq!(back, c);
        assert_eq!(back.fingerprint(), c.fingerprint());
    }

    #[test]
    fn format_is_checked_before_decoding() {
        let mut bytes = Content::empty("test").to_bytes();
        bytes[4] = 99;
        assert!(matches!(
            Content::from_bytes(&bytes),
            Err(LoadError::Format { found: 99, .. })
        ));
        assert!(matches!(
            Content::from_bytes(b"nope"),
            Err(LoadError::NotAPack)
        ));
    }
}
