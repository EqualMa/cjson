use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub(super) struct EmptyArray();

impl From<super::EmptyArray> for EmptyArray {
    fn from(super::EmptyArray: super::EmptyArray) -> Self {
        Self()
    }
}

impl From<EmptyArray> for super::EmptyArray {
    fn from(EmptyArray(): EmptyArray) -> Self {
        Self
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EmptyObject {}

impl From<super::EmptyObject> for EmptyObject {
    fn from(super::EmptyObject: super::EmptyObject) -> Self {
        Self {}
    }
}

impl From<EmptyObject> for super::EmptyObject {
    fn from(EmptyObject {}: EmptyObject) -> Self {
        Self
    }
}
