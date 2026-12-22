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

#[derive(Serialize)]
pub(crate) struct ChainObject<A, B> {
    #[serde(flatten)]
    a: A,
    #[serde(flatten)]
    b: B,
}

impl<A, B> Serialize for crate::values::ChainObject<A, B>
where
    A: Serialize,
    B: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        <ChainObject<&A, &B> as Serialize>::serialize(
            &ChainObject {
                a: &self.0,
                b: &self.1,
            },
            serializer,
        )
    }
}

mod chain_string;

impl<A: Serialize, B: Serialize> Serialize for crate::values::ChainString<A, B> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut error = Default::default();
        let out =
            serializer.collect_str(&self::chain_string::SerChainString::<_, _, S::Error> {
                s: self,
                error: &mut error,
            })?;

        if let Some(error) = error.into_inner() {
            return Err(error);
        }

        Ok(out)
    }
}

mod object_of_iter;
