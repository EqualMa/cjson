use super::{IntoJson, IntoJsonKeyColonValue, ToJson, ToJsonKeyColonValue, json_kinds};

pub(super) mod sealed {
    use crate::ser::{IntoJson, json_kinds};

    pub trait ToJsonKeyColonValue {
        type ToJsonKey<'a>: IntoJson<JsonKind = json_kinds::JsonString>
        where
            Self: 'a;
        type ToJsonValue<'a>: IntoJson
        where
            Self: 'a;
        fn to_json_key_value(&self) -> (Self::ToJsonKey<'_>, Self::ToJsonValue<'_>);
    }
}

pub trait Sealed {
    type IntoJsonKey: IntoJson<JsonKind = json_kinds::JsonString>;
    type IntoJsonValue: IntoJson;
    fn into_json_key_value(self) -> (Self::IntoJsonKey, Self::IntoJsonValue);
}

impl<K: IntoJson<JsonKind = json_kinds::JsonString>, V: IntoJson> Sealed for (K, V) {
    type IntoJsonKey = K;
    type IntoJsonValue = V;

    fn into_json_key_value(self) -> (Self::IntoJsonKey, Self::IntoJsonValue) {
        self
    }
}
impl<K: IntoJson<JsonKind = json_kinds::JsonString>, V: IntoJson> IntoJsonKeyColonValue for (K, V) {}

impl<'a, T: ?Sized + ToJsonKeyColonValue> Sealed for &'a T {
    type IntoJsonKey = T::ToJsonKey<'a>;
    type IntoJsonValue = T::ToJsonValue<'a>;

    fn into_json_key_value(self) -> (Self::IntoJsonKey, Self::IntoJsonValue) {
        T::to_json_key_value(self)
    }
}
impl<T: ?Sized + ToJsonKeyColonValue> IntoJsonKeyColonValue for &T {}

impl<K: ToJson<ToJsonKind = json_kinds::JsonString>, V: ToJson> sealed::ToJsonKeyColonValue
    for (K, V)
{
    type ToJsonKey<'a>
        = &'a K
    where
        Self: 'a;

    type ToJsonValue<'a>
        = &'a V
    where
        Self: 'a;

    fn to_json_key_value(&self) -> (Self::ToJsonKey<'_>, Self::ToJsonValue<'_>) {
        (&self.0, &self.1)
    }
}
impl<K: ToJson<ToJsonKind = json_kinds::JsonString>, V: ToJson> ToJsonKeyColonValue for (K, V) {}

impl<'t, T: ToJsonKeyColonValue> sealed::ToJsonKeyColonValue for &'t T {
    type ToJsonKey<'a>
        = T::ToJsonKey<'t>
    where
        Self: 'a;

    type ToJsonValue<'a>
        = T::ToJsonValue<'t>
    where
        Self: 'a;

    fn to_json_key_value(&self) -> (Self::ToJsonKey<'_>, Self::ToJsonValue<'_>) {
        T::to_json_key_value(self)
    }
}
impl<T: ToJsonKeyColonValue> ToJsonKeyColonValue for &T {}
