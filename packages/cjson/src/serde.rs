use core::fmt;

use serde::{Deserialize, Serialize, de::Visitor};

use crate::values::Null;

impl Serialize for Null {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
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
