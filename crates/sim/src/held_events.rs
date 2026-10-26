use crate::world::World;
use serde::ser::{self, Serialize};

/// The ids of every event the state of `world` holds a reference to, with repeats, found by walking the world as a serializer
/// walks it. The chronicle, the propagation history and the sealed commitments hold none that matter and are not read.
pub(crate) fn held_events(world: &World) -> Vec<u32> {
    let mut found = Vec::new();
    a2_base::ids::walking_events_held(|| world.serialize(&mut Walk(&mut found)).expect("a walk for held events cannot fail"));
    found
}

struct Walk<'a>(&'a mut Vec<u32>);

#[derive(Debug)]
struct Never;
impl std::fmt::Display for Never { fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("a walk for held events cannot fail") } }
impl std::error::Error for Never {}
impl ser::Error for Never { fn custom<T: std::fmt::Display>(_: T) -> Self { Never } }

macro_rules! skipped { ($($method:ident($($ty:ty)?)),* $(,)?) => { $(fn $method(self, $(_: $ty)?) -> Result<(), Never> { Ok(()) })* } }

impl<'a, 'b> ser::Serializer for &'b mut Walk<'a> {
    type Ok = ();
    type Error = Never;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;
    skipped!(serialize_bool(bool), serialize_i8(i8), serialize_i16(i16), serialize_i32(i32), serialize_i64(i64), serialize_u8(u8), serialize_u16(u16), serialize_u64(u64), serialize_f32(f32), serialize_f64(f64), serialize_char(char), serialize_str(&str), serialize_bytes(&[u8]), serialize_none(), serialize_unit());
    fn serialize_u32(self, _: u32) -> Result<(), Never> { Ok(()) }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<(), Never> { value.serialize(self) }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Never> { Ok(()) }
    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Never> { Ok(()) }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, name: &'static str, value: &T) -> Result<(), Never> {
        if name == "EventId" {
            struct Id(u32);
            impl ser::Serializer for Id { type Ok = u32; type Error = Never; type SerializeSeq = ser::Impossible<u32, Never>; type SerializeTuple = ser::Impossible<u32, Never>; type SerializeTupleStruct = ser::Impossible<u32, Never>; type SerializeTupleVariant = ser::Impossible<u32, Never>; type SerializeMap = ser::Impossible<u32, Never>; type SerializeStruct = ser::Impossible<u32, Never>; type SerializeStructVariant = ser::Impossible<u32, Never>;
                fn serialize_u32(self, value: u32) -> Result<u32, Never> { Ok(value) }
                fn serialize_bool(self, _: bool) -> Result<u32, Never> { Err(Never) } fn serialize_i8(self, _: i8) -> Result<u32, Never> { Err(Never) } fn serialize_i16(self, _: i16) -> Result<u32, Never> { Err(Never) } fn serialize_i32(self, _: i32) -> Result<u32, Never> { Err(Never) } fn serialize_i64(self, _: i64) -> Result<u32, Never> { Err(Never) } fn serialize_u8(self, _: u8) -> Result<u32, Never> { Err(Never) } fn serialize_u16(self, _: u16) -> Result<u32, Never> { Err(Never) } fn serialize_u64(self, _: u64) -> Result<u32, Never> { Err(Never) } fn serialize_f32(self, _: f32) -> Result<u32, Never> { Err(Never) } fn serialize_f64(self, _: f64) -> Result<u32, Never> { Err(Never) } fn serialize_char(self, _: char) -> Result<u32, Never> { Err(Never) } fn serialize_str(self, _: &str) -> Result<u32, Never> { Err(Never) } fn serialize_bytes(self, _: &[u8]) -> Result<u32, Never> { Err(Never) } fn serialize_none(self) -> Result<u32, Never> { Err(Never) }
                fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<u32, Never> { Err(Never) } fn serialize_unit(self) -> Result<u32, Never> { Err(Never) } fn serialize_unit_struct(self, _: &'static str) -> Result<u32, Never> { Err(Never) } fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<u32, Never> { Err(Never) }
                fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, _: &T) -> Result<u32, Never> { Err(Never) } fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<u32, Never> { Err(Never) }
                fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Never> { Err(Never) } fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, Never> { Err(Never) } fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeTupleStruct, Never> { Err(Never) } fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self::SerializeTupleVariant, Never> { Err(Never) } fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Never> { Err(Never) } fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeStruct, Never> { Err(Never) } fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self::SerializeStructVariant, Never> { Err(Never) }
            }
            self.0.push(value.serialize(Id(0))?);
            Ok(())
        } else { value.serialize(self) }
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, _: u32, _: &'static str, value: &T) -> Result<(), Never> { value.serialize(self) }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, Never> { Ok(self) }
    fn serialize_tuple(self, _: usize) -> Result<Self, Never> { Ok(self) }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Never> { Ok(self) }
    fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self, Never> { Ok(self) }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, Never> { Ok(self) }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Never> { Ok(self) }
    fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self, Never> { Ok(self) }
    fn is_human_readable(&self) -> bool { false }
}

macro_rules! elements { ($($trait:ident),*) => { $(impl<'a, 'b> ser::$trait for &'b mut Walk<'a> { type Ok = (); type Error = Never;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(&mut **self) }
    fn end(self) -> Result<(), Never> { Ok(()) } })* } }
elements!(SerializeSeq, SerializeTuple);
impl<'a, 'b> ser::SerializeTupleStruct for &'b mut Walk<'a> { type Ok = (); type Error = Never;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(&mut **self) }
    fn end(self) -> Result<(), Never> { Ok(()) } }
impl<'a, 'b> ser::SerializeTupleVariant for &'b mut Walk<'a> { type Ok = (); type Error = Never;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(&mut **self) }
    fn end(self) -> Result<(), Never> { Ok(()) } }
impl<'a, 'b> ser::SerializeMap for &'b mut Walk<'a> { type Ok = (); type Error = Never;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), Never> { key.serialize(&mut **self) }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(&mut **self) }
    fn end(self) -> Result<(), Never> { Ok(()) } }
impl<'a, 'b> ser::SerializeStruct for &'b mut Walk<'a> { type Ok = (); type Error = Never;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, _: &'static str, value: &T) -> Result<(), Never> { value.serialize(&mut **self) }
    fn end(self) -> Result<(), Never> { Ok(()) } }
impl<'a, 'b> ser::SerializeStructVariant for &'b mut Walk<'a> { type Ok = (); type Error = Never;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, _: &'static str, value: &T) -> Result<(), Never> { value.serialize(&mut **self) }
    fn end(self) -> Result<(), Never> { Ok(()) } }
