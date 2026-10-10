//! Allocation budgets for recursively decoding untrusted pack values.

use serde::de::{self, DeserializeSeed, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// Container items count sequence elements, struct/tuple fields, and map entries.
/// Text and byte buffers share an aggregate byte budget. Depth counts active
/// deserializer calls, including scalar leaves and option/newtype contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeLimits {
    pub max_container_items: usize,
    pub max_total_items: usize,
    pub max_string_bytes: usize,
    pub max_depth: usize,
}

impl DecodeLimits {
    pub const UNLIMITED: Self = Self {
        max_container_items: usize::MAX,
        max_total_items: usize::MAX,
        max_string_bytes: usize::MAX,
        max_depth: usize::MAX,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind { ContainerItems, TotalItems, StringBytes, Depth }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitExceeded { pub kind: LimitKind, pub limit: usize }

impl core::fmt::Display for LimitExceeded {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "decoded {:?} exceeds limit {}", self.kind, self.limit)
    }
}
impl std::error::Error for LimitExceeded {}

/// One budget can span all payloads in a release. A failed budget remains failed;
/// no caller can resume decoding after exceeding a limit and hide that failure.
#[derive(Debug)]
pub struct DecodeBudget {
    limits: DecodeLimits,
    total_items: usize,
    string_bytes: usize,
    depth: usize,
    failure: Option<LimitExceeded>,
}

impl DecodeBudget {
    pub fn new(limits: DecodeLimits) -> Self {
        Self { limits, total_items: 0, string_bytes: 0, depth: 0, failure: None }
    }
    pub fn failure(&self) -> Option<LimitExceeded> { self.failure }
    pub fn total_items(&self) -> usize { self.total_items }
    pub fn string_bytes(&self) -> usize { self.string_bytes }

    fn fail<E: de::Error>(&mut self, kind: LimitKind, limit: usize) -> E {
        let failure = *self.failure.get_or_insert(LimitExceeded { kind, limit });
        E::custom(failure)
    }
    fn item<E: de::Error>(&mut self, container_items: &mut usize) -> Result<(), E> {
        if *container_items >= self.limits.max_container_items {
            return Err(self.fail(LimitKind::ContainerItems, self.limits.max_container_items));
        }
        if self.total_items >= self.limits.max_total_items {
            return Err(self.fail(LimitKind::TotalItems, self.limits.max_total_items));
        }
        *container_items += 1;
        self.total_items += 1;
        Ok(())
    }
    fn bytes<E: de::Error>(&mut self, count: usize) -> Result<(), E> {
        if count > self.limits.max_string_bytes - self.string_bytes {
            return Err(self.fail(LimitKind::StringBytes, self.limits.max_string_bytes));
        }
        self.string_bytes += count;
        Ok(())
    }
}

/// Wrap every nested Serde entry point while leaving the wire format to its owner.
/// Pack codecs use slice-backed Postcard, which presents text/bytes to the visitor
/// before the destination's owned allocation. Allocation hints never reach it.
pub fn bounded<'de, T, D>(deserializer: D, budget: &mut DecodeBudget) -> Result<T, D::Error>
where T: Deserialize<'de>, D: Deserializer<'de> {
    let result = T::deserialize(Bounded { inner: deserializer, budget: &mut *budget });
    match budget.failure {
        Some(failure) => Err(de::Error::custom(failure)),
        None => result,
    }
}

struct Bounded<'a, D> { inner: D, budget: &'a mut DecodeBudget }
struct BoundedVisitor<'a, V> { inner: V, budget: &'a mut DecodeBudget }

macro_rules! deserialize_method {
    ($method:ident $(, $arg:ident: $ty:ty)*) => {
        fn $method<V: Visitor<'de>>(self, $($arg: $ty,)* visitor: V) -> Result<V::Value, D::Error> {
            if let Some(failure) = self.budget.failure { return Err(de::Error::custom(failure)); }
            if self.budget.depth >= self.budget.limits.max_depth {
                return Err(self.budget.fail(LimitKind::Depth, self.budget.limits.max_depth));
            }
            self.budget.depth += 1;
            let result = self.inner.$method($($arg,)* BoundedVisitor { inner: visitor, budget: &mut *self.budget });
            self.budget.depth -= 1;
            result
        }
    };
}

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Bounded<'_, D> {
    type Error = D::Error;
    fn is_human_readable(&self) -> bool { self.inner.is_human_readable() }
    deserialize_method!(deserialize_any);
    deserialize_method!(deserialize_bool);
    deserialize_method!(deserialize_i8);
    deserialize_method!(deserialize_i16);
    deserialize_method!(deserialize_i32);
    deserialize_method!(deserialize_i64);
    deserialize_method!(deserialize_i128);
    deserialize_method!(deserialize_u8);
    deserialize_method!(deserialize_u16);
    deserialize_method!(deserialize_u32);
    deserialize_method!(deserialize_u64);
    deserialize_method!(deserialize_u128);
    deserialize_method!(deserialize_char);
    deserialize_method!(deserialize_str);
    deserialize_method!(deserialize_bytes);
    deserialize_method!(deserialize_option);
    deserialize_method!(deserialize_unit);
    deserialize_method!(deserialize_unit_struct, name: &'static str);
    deserialize_method!(deserialize_newtype_struct, name: &'static str);
    deserialize_method!(deserialize_seq);
    deserialize_method!(deserialize_tuple, len: usize);
    deserialize_method!(deserialize_tuple_struct, name: &'static str, len: usize);
    deserialize_method!(deserialize_map);
    deserialize_method!(deserialize_struct, name: &'static str, fields: &'static [&'static str]);
    deserialize_method!(deserialize_enum, name: &'static str, variants: &'static [&'static str]);
    deserialize_method!(deserialize_identifier);
    deserialize_method!(deserialize_ignored_any);
    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> { self.deserialize_str(visitor) }
    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> { self.deserialize_bytes(visitor) }
    // Packs have no floating-point fields; reject these required Serde entry points.
    fn deserialize_f32<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, D::Error> { Err(de::Error::custom("floating-point pack values are unsupported")) }
    fn deserialize_f64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, D::Error> { Err(de::Error::custom("floating-point pack values are unsupported")) }
}

macro_rules! visit_scalar {
    ($method:ident, $ty:ty) => {
        fn $method<E: de::Error>(self, value: $ty) -> Result<V::Value, E> { self.inner.$method(value) }
    };
}

impl<'de, V: Visitor<'de>> Visitor<'de> for BoundedVisitor<'_, V> {
    type Value = V::Value;
    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { self.inner.expecting(f) }
    visit_scalar!(visit_bool, bool);
    visit_scalar!(visit_i8, i8);
    visit_scalar!(visit_i16, i16);
    visit_scalar!(visit_i32, i32);
    visit_scalar!(visit_i64, i64);
    visit_scalar!(visit_i128, i128);
    visit_scalar!(visit_u8, u8);
    visit_scalar!(visit_u16, u16);
    visit_scalar!(visit_u32, u32);
    visit_scalar!(visit_u64, u64);
    visit_scalar!(visit_u128, u128);
    visit_scalar!(visit_char, char);
    fn visit_str<E: de::Error>(self, value: &str) -> Result<V::Value, E> {
        self.budget.bytes(value.len())?;
        self.inner.visit_str(value)
    }
    fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<V::Value, E> {
        self.budget.bytes(value.len())?;
        self.inner.visit_borrowed_str(value)
    }
    fn visit_string<E: de::Error>(self, value: String) -> Result<V::Value, E> {
        self.budget.bytes(value.len())?;
        self.inner.visit_string(value)
    }
    fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<V::Value, E> {
        self.budget.bytes(value.len())?;
        self.inner.visit_bytes(value)
    }
    fn visit_borrowed_bytes<E: de::Error>(self, value: &'de [u8]) -> Result<V::Value, E> {
        self.budget.bytes(value.len())?;
        self.inner.visit_borrowed_bytes(value)
    }
    fn visit_byte_buf<E: de::Error>(self, value: Vec<u8>) -> Result<V::Value, E> {
        self.budget.bytes(value.len())?;
        self.inner.visit_byte_buf(value)
    }
    fn visit_none<E: de::Error>(self) -> Result<V::Value, E> { self.inner.visit_none() }
    fn visit_unit<E: de::Error>(self) -> Result<V::Value, E> { self.inner.visit_unit() }
    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<V::Value, D::Error> {
        self.inner.visit_some(Bounded { inner: deserializer, budget: self.budget })
    }
    fn visit_newtype_struct<D: Deserializer<'de>>(self, deserializer: D) -> Result<V::Value, D::Error> {
        self.inner.visit_newtype_struct(Bounded { inner: deserializer, budget: self.budget })
    }
    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<V::Value, A::Error> {
        self.inner.visit_seq(BoundedSeq { inner: seq, budget: self.budget, count: 0 })
    }
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<V::Value, A::Error> {
        self.inner.visit_map(BoundedMap { inner: map, budget: self.budget, count: 0 })
    }
    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<V::Value, A::Error> {
        self.inner.visit_enum(BoundedEnum { inner: data, budget: self.budget })
    }
}

struct BoundedSeed<'a, S> { inner: S, budget: &'a mut DecodeBudget, count: Option<&'a mut usize> }
impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for BoundedSeed<'_, S> {
    type Value = S::Value;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<S::Value, D::Error> {
        // Charging inside the seed distinguishes a real element from final None.
        if let Some(count) = self.count { self.budget.item(count)?; }
        self.inner.deserialize(Bounded { inner: deserializer, budget: self.budget })
    }
}
struct BoundedSeq<'a, A> { inner: A, budget: &'a mut DecodeBudget, count: usize }
impl<'de, A: SeqAccess<'de>> SeqAccess<'de> for BoundedSeq<'_, A> {
    type Error = A::Error;
    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, A::Error> {
        self.inner.next_element_seed(BoundedSeed { inner: seed, budget: self.budget, count: Some(&mut self.count) })
    }
    fn size_hint(&self) -> Option<usize> { None }
}
struct BoundedMap<'a, A> { inner: A, budget: &'a mut DecodeBudget, count: usize }
impl<'de, A: MapAccess<'de>> MapAccess<'de> for BoundedMap<'_, A> {
    type Error = A::Error;
    fn next_key_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, A::Error> {
        self.inner.next_key_seed(BoundedSeed { inner: seed, budget: self.budget, count: Some(&mut self.count) })
    }
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, A::Error> {
        self.inner.next_value_seed(BoundedSeed { inner: seed, budget: self.budget, count: None })
    }
    fn size_hint(&self) -> Option<usize> { None }
}
struct BoundedEnum<'a, A> { inner: A, budget: &'a mut DecodeBudget }
impl<'a, 'de, A: EnumAccess<'de>> EnumAccess<'de> for BoundedEnum<'a, A> {
    type Error = A::Error;
    type Variant = BoundedVariant<'a, A::Variant>;
    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Self::Variant), A::Error> {
        let (value, inner) = self.inner.variant_seed(BoundedSeed { inner: seed, budget: &mut *self.budget, count: None })?;
        Ok((value, BoundedVariant { inner, budget: self.budget }))
    }
}
struct BoundedVariant<'a, A> { inner: A, budget: &'a mut DecodeBudget }
impl<'de, A: VariantAccess<'de>> VariantAccess<'de> for BoundedVariant<'_, A> {
    type Error = A::Error;
    fn unit_variant(self) -> Result<(), A::Error> { self.inner.unit_variant() }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, A::Error> {
        self.inner.newtype_variant_seed(BoundedSeed { inner: seed, budget: self.budget, count: None })
    }
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, A::Error> {
        self.inner.tuple_variant(len, BoundedVisitor { inner: visitor, budget: self.budget })
    }
    fn struct_variant<V: Visitor<'de>>(self, fields: &'static [&'static str], visitor: V) -> Result<V::Value, A::Error> {
        self.inner.struct_variant(fields, BoundedVisitor { inner: visitor, budget: self.budget })
    }
}
