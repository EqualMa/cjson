use core::fmt;

use serde::{Deserialize, Serialize, Serializer, de::Visitor};

use crate::values::Null;

impl Serialize for Null {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_unit()
    }
}

impl<'a> Deserialize<'a> for Null {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'a>,
    {
        struct ValueVisitor;

        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = Null;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("null")
            }

            #[inline]
            fn visit_none<E>(self) -> Result<Null, E> {
                Ok(Null)
            }

            #[inline]
            fn visit_unit<E>(self) -> Result<Null, E> {
                Ok(Null)
            }
        }

        deserializer.deserialize_any(ValueVisitor)
    }
}

mod chain_bad_type;

mod chain_array;

impl<A: Serialize, B: Serialize> Serialize for crate::values::ChainArray<A, B> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq as _;

        use self::chain_array::SerArray;

        let mut ss = serializer.serialize_seq(None)?;
        self.0.serialize(SerArray(&mut ss))?;
        self.1.serialize(SerArray(&mut ss))?;

        ss.end()
    }
}

#[cfg(feature = "alloc")]
mod chain_object;

#[cfg(feature = "alloc")]
impl<A: Serialize, B: Serialize> Serialize for crate::values::ChainObject<A, B> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeMap as _;

        use self::chain_object::SerObject;

        let mut ss = serializer.serialize_map(None)?;
        self.0.serialize(SerObject(&mut ss))?;
        self.1.serialize(SerObject(&mut ss))?;

        ss.end()
    }
}

mod chain_string;

impl<A: Serialize, B: Serialize> Serialize for crate::values::ChainString<A, B> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(&self::chain_string::SerChainString(self))
    }
}
