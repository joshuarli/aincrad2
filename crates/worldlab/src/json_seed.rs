//! Exact simulation seeds at JSON boundaries retain their full native width.
use serde::{Deserialize,Serialize};

pub(super) fn parse(value:&str)->Result<u64,&'static str> {
    if value.is_empty()||value.len()>20||!value.bytes().all(|byte|byte.is_ascii_digit())||(value.len()>1&&value.starts_with('0')) {return Err("seed must be a canonical unsigned decimal string");}
    value.parse().map_err(|_|"seed exceeds the u64 range")
}
pub(super) fn serialize<S:serde::Serializer>(seed:&u64,serializer:S)->Result<S::Ok,S::Error> {serializer.serialize_str(&seed.to_string())}
pub(super) fn deserialize<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<u64,D::Error> {
    parse(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}
pub(super) mod many {
    use super::*;
    pub(crate) fn serialize<S:serde::Serializer>(seeds:&[u64],serializer:S)->Result<S::Ok,S::Error> {seeds.iter().map(u64::to_string).collect::<Vec<_>>().serialize(serializer)}
    pub(crate) fn deserialize<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<Vec<u64>,D::Error> {
        Vec::<String>::deserialize(deserializer)?.iter().map(|seed|parse(seed).map_err(serde::de::Error::custom)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug,PartialEq,Eq,Serialize,Deserialize)]
    struct Seed(#[serde(with="super")] u64);
    #[test]
    fn seeds_require_canonical_decimal_strings_across_the_full_native_range() {
        for value in [0,1,9_007_199_254_740_991,9_007_199_254_740_992,u64::MAX] {
            let bytes=a2_release::canonical_json(&Seed(value)).unwrap();assert_eq!(serde_json::from_slice::<Seed>(&bytes).unwrap(),Seed(value));assert_eq!(serde_json::from_slice::<String>(&bytes).unwrap(),value.to_string());
        }
        for value in ["","00","01","+1","-1"," 1","1 ","1.0","1e3","١","18446744073709551616","184467440737095516150"] {
            assert!(serde_json::from_slice::<Seed>(&serde_json::to_vec(value).unwrap()).is_err(),"{value:?}");
        }
        for bytes in [b"1".as_slice(),b"18446744073709551615",b"null",b"true"] {assert!(serde_json::from_slice::<Seed>(bytes).is_err());}
        let parsed=super::super::parse(["run","--release","artifact","--seed","18446744073709551615"].map(std::ffi::OsString::from)).unwrap();
        assert!(matches!(parsed,super::super::Parsed::Command(super::super::Cmd::Run {options}) if options.seed==u64::MAX));
    }
}
