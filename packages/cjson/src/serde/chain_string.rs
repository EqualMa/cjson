use core::{
    cell::RefCell,
    error::Error as StdError,
    fmt::{self, Display},
    marker::PhantomData,
};

use serde::{
    Serialize, Serializer,
    ser::{self, Impossible},
};

use crate::values::ChainString;

use super::chain_bad_type::MsgChainBadType;

pub(crate) struct SerChainString<'a, A: Serialize, B: Serialize, E: ser::Error> {
    pub s: &'a ChainString<A, B>,
    pub error: &'a RefCell<Option<E>>,
}

impl<'a, A: Serialize, B: Serialize, E: ser::Error> Display for SerChainString<'a, A, B, E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { s, error } = *self;

        if error.borrow().is_some() {
            // previous call of SerChainString::fmt has errored.
            return Ok(());
        }

        match impl_fmt(s, f) {
            Ok(()) => Ok(()),
            Err(error) => {
                let error: E = error.into_custom_error()?;

                *self.error.borrow_mut() = Some(error);

                Ok(())
            }
        }
    }
}

fn impl_fmt<A: Serialize, B: Serialize, E: ser::Error>(
    s: &ChainString<A, B>,
    f: &mut core::fmt::Formatter<'_>,
) -> Result<(), Error<E>> {
    s.0.serialize(FmtOnlyStr(f, PhantomData))?;
    s.1.serialize(FmtOnlyStr(f, PhantomData))?;
    Ok(())
}

struct FmtOnlyStr<'a, 'b, E>(&'a mut core::fmt::Formatter<'b>, PhantomData<E>);

#[derive(Debug)]
enum Error<E> {
    Fmt(fmt::Error),
    UnexpectedType(CannotChainTypeToJsonString),
    Custom(E),
}

impl<E: ser::Error> Error<E> {
    fn into_custom_error(self) -> Result<E, fmt::Error> {
        match self {
            Error::Fmt(error) => Err(error),
            Error::UnexpectedType(this) => Ok(E::custom(this.to_msg())),
            Error::Custom(this) => Ok(this),
        }
    }
}

impl<E: fmt::Display> fmt::Display for Error<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Fmt(this) => this.fmt(f),
            Error::UnexpectedType(this) => this.fmt(f),
            Error::Custom(this) => this.fmt(f),
        }
    }
}

impl<E: ser::Error> StdError for Error<E> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Fmt(this) => Some(this),
            Error::UnexpectedType(this) => Some(this),
            // when std feature is not enabled for serde, ser::Error doesn't require StdError
            Error::Custom(_) => None,
        }
    }

    fn description(&self) -> &str {
        #[allow(deprecated)]
        match self {
            Error::Fmt(this) => this.description(),
            Error::UnexpectedType(this) => this.description(),
            Error::Custom(_) => "serde custom error for serialization",
        }
    }
}

impl<E: ser::Error> ser::Error for Error<E> {
    fn custom<T>(msg: T) -> Self
    where
        T: Display,
    {
        Self::Custom(E::custom(msg))
    }
}

#[derive(Debug)]
struct CannotChainTypeToJsonString(&'static str);

impl fmt::Display for CannotChainTypeToJsonString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.to_msg().fmt(f)
    }
}

impl StdError for CannotChainTypeToJsonString {
    fn description(&self) -> &'static str {
        "cannot chain value to json string"
    }
}

impl CannotChainTypeToJsonString {
    fn to_msg(&self) -> MsgChainBadType<&'static str, &'static str> {
        MsgChainBadType(self.0, "json string")
    }
}

fn err<T, E>(unexpected_type: &'static str) -> Result<T, Error<E>> {
    Err(Error::UnexpectedType(CannotChainTypeToJsonString(
        unexpected_type,
    )))
}

impl<'a, 'b, E: ser::Error> Serializer for FmtOnlyStr<'a, 'b, E> {
    type Ok = ();
    type Error = Error<E>;

    type SerializeSeq = Impossible<Self::Ok, Self::Error>;
    type SerializeTuple = Impossible<Self::Ok, Self::Error>;
    type SerializeTupleStruct = Impossible<Self::Ok, Self::Error>;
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
        // TODO: ?
        err("char")
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        self.0.write_str(v).map_err(Error::Fmt)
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
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        self.0.write_str(variant).map_err(Error::Fmt)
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
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        err("newtype variant")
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
        value.fmt(self.0).map_err(Error::Fmt)
    }
}
