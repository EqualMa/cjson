use std::{borrow::Borrow, rc::Rc, sync::Arc};

pub mod fake_iter;

pub trait TypeFromInput {
    /// An implicit bound is that `Self::InputType` must [Serialize](serde::Serialize) like `Self`.
    type InputType: Into<Box<Self>> + Into<Rc<Self>> + Into<Arc<Self>> + Borrow<Self>;
}

impl<T> TypeFromInput for T {
    type InputType = T;
}

impl TypeFromInput for str {
    type InputType = &'static str;
}

impl<T> TypeFromInput for [T] {
    type InputType = Vec<T>;
}
