use std::collections::BTreeSet;
use serde::de::{DeserializeOwned, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use crate::ReleaseError;

struct UniqueKeys<'a> { duplicate: &'a mut Option<String> }
impl<'de> DeserializeSeed<'de> for UniqueKeys<'_> {
    type Value = ();
    fn deserialize<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> { deserializer.deserialize_any(self) }
}
impl<'de> Visitor<'de> for UniqueKeys<'_> {
    type Value = ();
    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("JSON with unique object keys") }
    fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<(), E> { Ok(()) }
    fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<(), E> { Ok(()) }
    fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<(), E> { Ok(()) }
    fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<(), E> { Ok(()) }
    fn visit_unit<E: serde::de::Error>(self) -> Result<(), E> { Ok(()) }
    fn visit_none<E: serde::de::Error>(self) -> Result<(), E> { Ok(()) }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while seq.next_element_seed(UniqueKeys { duplicate: &mut *self.duplicate })?.is_some() {}
        Ok(())
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut keys = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key.clone()) { *self.duplicate = Some(key); return Err(serde::de::Error::custom("duplicate object field")); }
            map.next_value_seed(UniqueKeys { duplicate: &mut *self.duplicate })?;
        }
        Ok(())
    }
}

// A preliminary streaming pass retains duplicate identity before typed Serde
// validation; deserializing into JSON Value would discard repeated keys.
pub(crate) fn strict_json<T: DeserializeOwned>(bytes: &[u8], payload: &str) -> Result<T, ReleaseError> {
    let invalid = |error: serde_json::Error| ReleaseError::InvalidJson { payload: payload.into(), message: error.to_string() };
    let mut duplicate = None;
    let mut scanner = serde_json::Deserializer::from_slice(bytes);
    if let Err(error) = (UniqueKeys { duplicate: &mut duplicate }).deserialize(&mut scanner) {
        return match duplicate { Some(field) => Err(ReleaseError::DuplicateField { payload: payload.into(), field }), None => Err(invalid(error)) };
    }
    scanner.end().map_err(invalid)?;
    let mut typed = serde_json::Deserializer::from_slice(bytes);
    let value = T::deserialize(&mut typed).map_err(invalid)?;
    typed.end().map_err(invalid)?;
    Ok(value)
}

pub fn decode_json<T: DeserializeOwned>(bytes: &[u8], payload: &str) -> Result<T, ReleaseError> { strict_json(bytes, payload) }

// The release schemas use only exact integers within the JSON interoperable
// range. Decimal lengths and wider identity input values are strings; accepting
// floating numbers here would require a different number serialization contract.
pub fn canonical_json<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, ReleaseError> {
    let invalid = |message| ReleaseError::InvalidManifest { message };
    let value = serde_json::to_value(value).map_err(|error| invalid(error.to_string()))?;
    let mut bytes = Vec::new();
    fn write(value: &serde_json::Value, bytes: &mut Vec<u8>) -> Result<(), ReleaseError> {
        use serde_json::Value;
        let invalid = |message: &str| ReleaseError::InvalidManifest { message: message.into() };
        match value {
            Value::Null => bytes.extend_from_slice(b"null"),
            Value::Bool(value) => bytes.extend_from_slice(if *value { b"true" } else { b"false" }),
            Value::Number(number) => {
                const SAFE: u64 = 9_007_199_254_740_991;
                let exact = number.as_u64().is_some_and(|value| value<=SAFE) || number.as_i64().is_some_and(|value| value>=-(SAFE as i64) && value<=SAFE as i64);
                if !exact { return Err(invalid("canonical release JSON requires exact safe integers")); }
                bytes.extend_from_slice(number.to_string().as_bytes());
            }
            Value::String(text) => bytes.extend_from_slice(&serde_json::to_vec(text).map_err(|_| invalid("cannot encode canonical string"))?),
            Value::Array(values) => {
                bytes.push(b'[');
                for (index, value) in values.iter().enumerate() { if index!=0 { bytes.push(b','); } write(value, bytes)?; }
                bytes.push(b']');
            }
            Value::Object(values) => {
                let mut keys: Vec<_> = values.keys().collect();
                keys.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
                bytes.push(b'{');
                for (index, key) in keys.into_iter().enumerate() {
                    if index!=0 { bytes.push(b','); }
                    bytes.extend_from_slice(&serde_json::to_vec(key).map_err(|_| invalid("cannot encode canonical key"))?);
                    bytes.push(b':'); write(&values[key], bytes)?;
                }
                bytes.push(b'}');
            }
        }
        Ok(())
    }
    write(&value, &mut bytes)?;
    Ok(bytes)
}
