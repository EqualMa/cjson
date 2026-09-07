use alloc::vec::Vec;
use core::fmt;
use serde::{
    Serialize, Serializer,
    ser::{
        self, Impossible, SerializeMap, SerializeStruct, SerializeStructVariant,
        SerializeTupleVariant,
    },
};

use self::content::{Content, ContentSerializer};

pub(crate) struct SerObject<'a, S: SerializeMap>(pub &'a mut S);

fn err<T, E: ser::Error>(v: impl fmt::Display) -> Result<T, E> {
    Err(E::custom(super::chain_bad_type::MsgChainBadType(
        v,
        "a json object",
    )))
}

impl<'a, S: SerializeMap> Serializer for SerObject<'a, S> {
    type Ok = ();
    type Error = S::Error;

    type SerializeSeq = Impossible<Self::Ok, Self::Error>;
    type SerializeTuple = Impossible<Self::Ok, Self::Error>;
    type SerializeTupleStruct = Impossible<Self::Ok, Self::Error>;

    type SerializeTupleVariant = ChainTupleVariant<'a, S>;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = ChainStructVariant<'a, S>;

    fn serialize_bool(self, _v: bool) -> Result<Self::Ok, Self::Error> {
        err("bool")
    }

    fn serialize_i8(self, _v: i8) -> Result<Self::Ok, Self::Error> {
        err("i8")
    }

    fn serialize_i16(self, _v: i16) -> Result<Self::Ok, Self::Error> {
        err("i16")
    }

    fn serialize_i32(self, _v: i32) -> Result<Self::Ok, Self::Error> {
        err("i32")
    }

    fn serialize_i64(self, _v: i64) -> Result<Self::Ok, Self::Error> {
        err("i64")
    }

    fn serialize_u8(self, _v: u8) -> Result<Self::Ok, Self::Error> {
        err("u8")
    }

    fn serialize_u16(self, _v: u16) -> Result<Self::Ok, Self::Error> {
        err("u16")
    }

    fn serialize_u32(self, _v: u32) -> Result<Self::Ok, Self::Error> {
        err("u32")
    }

    fn serialize_u64(self, _v: u64) -> Result<Self::Ok, Self::Error> {
        err("u64")
    }

    fn serialize_f32(self, _v: f32) -> Result<Self::Ok, Self::Error> {
        err("f32")
    }

    fn serialize_f64(self, _v: f64) -> Result<Self::Ok, Self::Error> {
        err("f64")
    }

    fn serialize_char(self, _v: char) -> Result<Self::Ok, Self::Error> {
        err("char")
    }

    fn serialize_str(self, _v: &str) -> Result<Self::Ok, Self::Error> {
        err("str")
    }

    fn serialize_bytes(self, _v: &[u8]) -> Result<Self::Ok, Self::Error> {
        err("bytes")
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        err("None")
    }

    fn serialize_some<T>(self, _: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("Some")
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        err("unit")
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        err("unit struct")
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        err("unit variant")
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        self.0.serialize_entry(variant, value)
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        err("seq")
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        err("tuple")
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        err("tuple struct")
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Ok(ChainTupleVariant::new(self.0, variant, len))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(self)
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(self)
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(ChainStructVariant::new(self.0, variant, len))
    }
}

// TODO: we doesn't restrict key to string type
impl<S: SerializeMap> SerializeMap for SerObject<'_, S> {
    type Ok = ();
    type Error = S::Error;

    fn serialize_key<T>(&mut self, key: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        self.0.serialize_key(key)
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        self.0.serialize_value(value)
    }

    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<(), Self::Error>
    where
        K: ?Sized + Serialize,
        V: ?Sized + Serialize,
    {
        self.0.serialize_entry(key, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(())
    }
}
impl<S: SerializeMap> SerializeStruct for SerObject<'_, S> {
    type Ok = ();
    type Error = S::Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        self.0.serialize_entry(key, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(())
    }
}
impl<S: SerializeMap> SerializeStructVariant for SerObject<'_, S> {
    type Ok = ();
    type Error = S::Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        self.0.serialize_entry(key, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(())
    }
}

mod content;

pub(crate) struct ChainTupleVariant<'a, M> {
    map: &'a mut M,
    variant: &'static str,
    fields: Vec<Content>,
}

impl<'a, M> ChainTupleVariant<'a, M> {
    fn new(map: &'a mut M, variant: &'static str, len: usize) -> Self {
        Self {
            map,
            variant,
            fields: Vec::with_capacity(len),
        }
    }
}

impl<'a, M: SerializeMap> SerializeTupleVariant for ChainTupleVariant<'a, M> {
    type Ok = ();
    type Error = M::Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        let value = value.serialize(ContentSerializer::<M::Error>::new())?;
        self.fields.push(value);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        self.map.serialize_entry(self.variant, &self.fields)
    }
}

pub struct ChainStructVariant<'a, M> {
    map: &'a mut M,
    variant: &'static str,
    fields: Vec<(&'static str, Content)>,
}

impl<'a, M> ChainStructVariant<'a, M> {
    pub fn new(map: &'a mut M, variant: &'static str, len: usize) -> Self {
        Self {
            map,
            variant,
            fields: Vec::with_capacity(len),
        }
    }
}

impl<M: SerializeMap> SerializeStructVariant for ChainStructVariant<'_, M> {
    type Ok = ();
    type Error = M::Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), M::Error>
    where
        T: ?Sized + Serialize,
    {
        let value = value.serialize(ContentSerializer::<M::Error>::new())?;
        self.fields.push((key, value));
        Ok(())
    }

    fn end(self) -> Result<(), M::Error> {
        self.map.serialize_entry(self.variant, &self.fields)
    }
}
