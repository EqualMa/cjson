use core::fmt;

use serde::{
    Deserialize, Serialize, Serializer,
    de::{self, Visitor},
};

use crate::values::{False, Finite, MaybeFinite, Null, True};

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

impl Serialize for False {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bool(false)
    }
}

impl Serialize for True {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bool(true)
    }
}

impl<'de> Deserialize<'de> for False {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        bool::deserialize(deserializer).and_then(|v| {
            if v {
                Err(de::Error::custom("expect False"))
            } else {
                Ok(Self)
            }
        })
    }
}

impl<'de> Deserialize<'de> for True {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        bool::deserialize(deserializer).and_then(|v| {
            if v {
                Ok(Self)
            } else {
                Err(de::Error::custom("expect True"))
            }
        })
    }
}

impl<'de, T: Deserialize<'de> + MaybeFinite + fmt::Debug> Deserialize<'de> for Finite<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        T::deserialize(deserializer).and_then(|v| T::try_into_finite(v).map_err(de::Error::custom))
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

mod object_of_iter;
