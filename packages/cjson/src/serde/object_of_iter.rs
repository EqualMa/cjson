use serde::{
    Serialize, Serializer,
    ser::{self, Impossible, SerializeMap, SerializeSeq, SerializeTuple, SerializeTupleStruct},
};

use crate::{ser::IntoJsonKeyColonValue, values::ObjectOfIter};

use core::fmt::Display;

struct Msg<V>(pub V);

impl<V: Display> Display for Msg<V> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self(value) = self;
        write!(f, "cannot serialize {value} inside ObjectOfIter")
    }
}

fn err<T, E: ser::Error>(v: impl Display) -> Result<T, E> {
    Err(E::custom(Msg(v)))
}

impl<I: IntoIterator<Item: IntoJsonKeyColonValue> + Serialize> Serialize for ObjectOfIter<I> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(SerObjectOfIter { ser: serializer })
    }
}

struct SerObjectOfIter<S> {
    ser: S,
}

impl<S: Serializer> Serializer for SerObjectOfIter<S> {
    type Ok = S::Ok;
    type Error = S::Error;

    type SerializeSeq = SerializeSeqAsMap<S::SerializeMap>;
    type SerializeTuple = SerializeSeqAsMap<S::SerializeMap>;
    type SerializeTupleStruct = SerializeSeqAsMap<S::SerializeMap>;

    type SerializeTupleVariant = Impossible<Self::Ok, Self::Error>;
    type SerializeMap = S::SerializeMap;

    type SerializeStruct = Impossible<Self::Ok, Self::Error>;
    type SerializeStructVariant = Impossible<Self::Ok, Self::Error>;

    fn serialize_bool(self, _: bool) -> Result<Self::Ok, Self::Error> {
        err("bool")
    }

    fn serialize_i8(self, _: i8) -> Result<Self::Ok, Self::Error> {
        err("i8")
    }

    fn serialize_i16(self, _: i16) -> Result<Self::Ok, Self::Error> {
        err("i16")
    }

    fn serialize_i32(self, _: i32) -> Result<Self::Ok, Self::Error> {
        err("i32")
    }

    fn serialize_i64(self, _: i64) -> Result<Self::Ok, Self::Error> {
        err("i64")
    }

    fn serialize_u8(self, _: u8) -> Result<Self::Ok, Self::Error> {
        err("u8")
    }

    fn serialize_u16(self, _: u16) -> Result<Self::Ok, Self::Error> {
        err("u16")
    }

    fn serialize_u32(self, _: u32) -> Result<Self::Ok, Self::Error> {
        err("u32")
    }

    fn serialize_u64(self, _: u64) -> Result<Self::Ok, Self::Error> {
        err("u64")
    }

    fn serialize_f32(self, _: f32) -> Result<Self::Ok, Self::Error> {
        err("f32")
    }

    fn serialize_f64(self, _: f64) -> Result<Self::Ok, Self::Error> {
        err("f64")
    }

    fn serialize_char(self, _: char) -> Result<Self::Ok, Self::Error> {
        err("char")
    }

    fn serialize_str(self, _: &str) -> Result<Self::Ok, Self::Error> {
        err("str")
    }

    fn serialize_bytes(self, _: &[u8]) -> Result<Self::Ok, Self::Error> {
        err("bytes")
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        // TODO: ?
        self.ser.serialize_map(Some(0))?.end()
    }

    fn serialize_some<T>(self, value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        let mut map = self.ser.serialize_map(Some(1))?;
        () = [value].serialize(SerializeElementsAsEntries(&mut map))?;
        map.end()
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
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("newtype struct")
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("newtype variant")
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        let map = self.ser.serialize_map(len)?;
        Ok(SerializeSeqAsMap(map))
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        self.serialize_tuple(len)
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        err("tuple variant")
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        self.ser.serialize_map(len)
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        err("struct")
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        err("struct variant")
    }

    fn collect_str<T>(self, _: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Display,
    {
        err("collected strings")
    }
}

pub struct SerializeSeqAsMap<M: SerializeMap>(M);

impl<M: SerializeMap> SerializeSeq for SerializeSeqAsMap<M> {
    type Ok = M::Ok;
    type Error = M::Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(SerializeElementsAsEntries(&mut self.0))
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        self.0.end()
    }
}

impl<M: SerializeMap> SerializeTuple for SerializeSeqAsMap<M> {
    type Ok = M::Ok;
    type Error = M::Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        <Self as SerializeSeq>::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        <Self as SerializeSeq>::end(self)
    }
}

impl<M: SerializeMap> SerializeTupleStruct for SerializeSeqAsMap<M> {
    type Ok = M::Ok;
    type Error = M::Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        <Self as SerializeSeq>::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        <Self as SerializeSeq>::end(self)
    }
}

struct SerializeElementsAsEntries<'a, M: SerializeMap>(&'a mut M);

impl<'a, M: SerializeMap> Serializer for SerializeElementsAsEntries<'a, M> {
    type Ok = ();
    type Error = M::Error;

    type SerializeSeq = SerializeElementAsEntry<'a, M>;
    type SerializeTuple = SerializeElementAsEntry<'a, M>;
    type SerializeTupleStruct = SerializeElementAsEntry<'a, M>;

    type SerializeTupleVariant = Impossible<Self::Ok, Self::Error>;
    type SerializeMap = Impossible<Self::Ok, Self::Error>;
    type SerializeStruct = Impossible<Self::Ok, Self::Error>;
    type SerializeStructVariant = Impossible<Self::Ok, Self::Error>;

    fn serialize_bool(self, _: bool) -> Result<Self::Ok, Self::Error> {
        err("bool")
    }

    fn serialize_i8(self, _: i8) -> Result<Self::Ok, Self::Error> {
        err("i8")
    }

    fn serialize_i16(self, _: i16) -> Result<Self::Ok, Self::Error> {
        err("i16")
    }

    fn serialize_i32(self, _: i32) -> Result<Self::Ok, Self::Error> {
        err("i32")
    }

    fn serialize_i64(self, _: i64) -> Result<Self::Ok, Self::Error> {
        err("i64")
    }

    fn serialize_u8(self, _: u8) -> Result<Self::Ok, Self::Error> {
        err("u8")
    }

    fn serialize_u16(self, _: u16) -> Result<Self::Ok, Self::Error> {
        err("u16")
    }

    fn serialize_u32(self, _: u32) -> Result<Self::Ok, Self::Error> {
        err("u32")
    }

    fn serialize_u64(self, _: u64) -> Result<Self::Ok, Self::Error> {
        err("u64")
    }

    fn serialize_f32(self, _: f32) -> Result<Self::Ok, Self::Error> {
        err("f32")
    }

    fn serialize_f64(self, _: f64) -> Result<Self::Ok, Self::Error> {
        err("f64")
    }

    fn serialize_char(self, _: char) -> Result<Self::Ok, Self::Error> {
        err("char")
    }

    fn serialize_str(self, _: &str) -> Result<Self::Ok, Self::Error> {
        err("str")
    }

    fn serialize_bytes(self, _: &[u8]) -> Result<Self::Ok, Self::Error> {
        err("bytes")
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        err("none")
    }

    fn serialize_some<T>(self, _value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("some")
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
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("newtype struct")
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("newtype variant")
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        if let Some(len) = len {
            if len != 2 {
                return Err(ser::Error::custom(format_args!(
                    "expect sequence of exactly 2 elements for a key-value pair but will get {len} elements"
                )));
            }
        }

        Ok(self.into())
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        if len != 2 {
            return Err(ser::Error::custom(format_args!(
                "expect tuple of exactly 2 elements for a key-value pair but will get {len} elements"
            )));
        }

        Ok(self.into())
    }

    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        if len != 2 {
            return Err(ser::Error::custom(format_args!(
                "expect tuple struct {name} to have exactly 2 elements for a key-value pair \
                but there will be {len} elements"
            )));
        }

        Ok(self.into())
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        err("tuple variant")
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        err("map")
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        err("struct")
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        err("struct variant")
    }

    fn collect_str<T>(self, value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Display,
    {
        err("collected strings")
    }
}

enum EntryState {
    ExpectKey,
    ExpectValue,
    ExpectEnd,
}

struct SerializeElementAsEntry<'a, M: SerializeMap> {
    map: &'a mut M,
    state: EntryState,
}

impl<'a, M: SerializeMap> SerializeElementAsEntry<'a, M> {
    fn new(map: &'a mut M) -> Self {
        Self {
            map,
            state: EntryState::ExpectKey,
        }
    }
}

impl<'a, M: SerializeMap> From<SerializeElementsAsEntries<'a, M>>
    for SerializeElementAsEntry<'a, M>
{
    fn from(value: SerializeElementsAsEntries<'a, M>) -> Self {
        Self::new(value.0)
    }
}

impl<'a, M: SerializeMap> SerializeSeq for SerializeElementAsEntry<'a, M> {
    type Ok = ();
    type Error = M::Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        match self.state {
            EntryState::ExpectKey => {
                self.state = EntryState::ExpectValue;
                self.map.serialize_key(value)
            }
            EntryState::ExpectValue => {
                self.state = EntryState::ExpectEnd;
                self.map.serialize_value(value)
            }
            EntryState::ExpectEnd => Err(ser::Error::custom(
                "unexpected element after key-value pair",
            )),
        }
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        match self.state {
            EntryState::ExpectKey => Err(ser::Error::custom(
                "expect exactly 2 elements as key-value pair but got none",
            )),
            EntryState::ExpectValue => Err(ser::Error::custom(
                "expect exactly 2 elements as key-value pair but got 1",
            )),
            EntryState::ExpectEnd => Ok(()),
        }
    }
}
impl<'a, M: SerializeMap> SerializeTuple for SerializeElementAsEntry<'a, M> {
    type Ok = ();
    type Error = M::Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        <Self as SerializeSeq>::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        <Self as SerializeSeq>::end(self)
    }
}
impl<'a, M: SerializeMap> SerializeTupleStruct for SerializeElementAsEntry<'a, M> {
    type Ok = ();
    type Error = M::Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        <Self as SerializeSeq>::serialize_element(self, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        <Self as SerializeSeq>::end(self)
    }
}
