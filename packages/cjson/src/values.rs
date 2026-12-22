use ref_cast::{RefCastCustom, ref_cast_custom};

use crate::ser::{
    IntoJson, IntoJsonKeyColonValue, ToJsonByCopyIntoJson, helpers::json_fns, json_kinds,
};

pub use maybe_finite::MaybeFinite;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy)]
pub enum Never {}

mod never;

mod option;

#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(all(feature = "serde", feature = "alloc"), derive(serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[derive(Debug, Clone, Copy)]
pub enum Either<A, B> {
    A(A),
    B(B),
}

mod either;
#[cfg(feature = "either")]
mod extern_either;

#[derive(Debug, Clone, Copy)]
pub struct Null;

mod null_const;

#[derive(Debug, Clone, Copy)]
pub struct False;

#[derive(Debug, Clone, Copy)]
pub struct True;

crate::utils::impl_many!({
    {
        {
            use Null as JsonLiteral;
        }
        {
            use False as JsonLiteral;
        }
        {
            use True as JsonLiteral;
        }
    }

    impl IntoJson for JsonLiteral {
        type JsonKind = json_kinds::AnyValue;
        json_fns!({
            json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
            |self, w| w.consume_any_value(Self::JSON_VALUE_STR, ())
        });

        const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
    }

    impl ToJsonByCopyIntoJson for JsonLiteral {}
});

#[derive(Debug, Clone, Copy, RefCastCustom)]
#[repr(transparent)]
pub struct Number<T: ?Sized>(T);

impl<T> Number<T> {
    pub(crate) const fn new_without_validation(s: T) -> Self {
        Self(s)
    }
}
impl<T: ?Sized> Number<T> {
    #[ref_cast_custom]
    pub(crate) const fn ref_cast_without_validation(s: &T) -> &Self;
}

mod number;

#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[derive(Debug, Clone, Copy)]
pub struct Finite<T: MaybeFinite>(T);

mod maybe_finite;

impl Finite<f64> {
    pub const fn new_f64(v: f64) -> Option<Self> {
        if v.is_finite() { Some(Self(v)) } else { None }
    }
}

impl Finite<f32> {
    pub const fn new_f32(v: f32) -> Option<Self> {
        if v.is_finite() { Some(Self(v)) } else { None }
    }
}

mod float;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(from = "serde_empty::EmptyArray", into = "serde_empty::EmptyArray")
)]
#[derive(Debug, Clone, Copy)]
pub struct EmptyArray;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(from = "serde_empty::EmptyObject", into = "serde_empty::EmptyObject")
)]
#[derive(Debug, Clone, Copy)]
pub struct EmptyObject;

#[cfg(feature = "serde")]
mod serde_empty;

impl IntoJson for EmptyArray {
    type JsonKind = json_kinds::Array;

    json_fns!({
        json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
        |self, w| w.consume_empty_array(())
    });

    const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = true;
}

impl ToJsonByCopyIntoJson for EmptyArray {}

impl IntoJson for EmptyObject {
    type JsonKind = json_kinds::Object;

    json_fns!({
        json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
        |self, w| w.consume_empty_object(())
    });

    const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = true;
}

impl ToJsonByCopyIntoJson for EmptyObject {}

#[derive(Debug, Clone, Copy)]
pub struct ChainString<A, B>(pub A, pub B);
#[derive(Debug, Clone, Copy)]
pub struct ChainArray<A, B>(pub A, pub B);
/// When the `serde` feature is enabled,
/// only [`serde::Serialize`] is derived.
/// It is implemented with `#[serde(flatten)]`,
/// which uses serde’s internal buffering,
/// and does not support i128 or u128 as enum variant fields.
#[derive(Debug, Clone, Copy)]
pub struct ChainObject<A, B>(pub A, pub B);

mod chain;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy)]
pub struct ArrayOfIter<I: IntoIterator<Item: IntoJson>>(pub I);

#[derive(Debug, Clone, Copy)]
pub struct ObjectOfIter<I: IntoIterator<Item: IntoJsonKeyColonValue>>(pub I);

impl<I: IntoIterator<Item: IntoJson>> IntoJson for ArrayOfIter<I> {
    type JsonKind = json_kinds::Array;

    json_fns!({
        json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
        |self, w| w.consume_array_of_items(self.0, ())
    });

    const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
}

impl<I: IntoIterator<Item: IntoJsonKeyColonValue>> IntoJson for ObjectOfIter<I> {
    type JsonKind = json_kinds::Object;

    json_fns!({
        json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
        |self, w| w.consume_object_of_iter(self.0, ())
    });

    const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
}
