use std::borrow::Cow;

use crate::types::KnownImplTrait;

pub(crate) struct RustValue {
    code: Vec<CodeSegment>,
    generics: Vec<Generic>,
}

impl RustValue {
    pub(crate) fn from_code(code: impl Into<Cow<'static, str>>) -> Self {
        Self {
            code: vec![CodeSegment::Code(code.into())],
            generics: vec![],
        }
    }

    pub(crate) fn from_known_impl_trait<T: KnownImplTrait>() -> Self {
        Self {
            code: vec![CodeSegment::Variable(0)],
            generics: vec![Generic {
                bounds: T::bounds(),
                gen_value: Generate::Fn(T::arbitrary_value),
            }],
        }
    }

    pub(crate) fn make_variable_of_uninhabited_type(ty: impl Into<Cow<'static, str>>) -> Self {
        let ty = ty.into();
        Self {
            code: vec![CodeSegment::VariableOfUninhabitedType { ty }],
            generics: vec![],
        }
    }
}

enum CodeSegment {
    Code(Cow<'static, str>),
    Variable(usize),
    VariableOfUninhabitedType { ty: Cow<'static, str> },
}

struct Generic {
    bounds: Cow<'static, str>,
    gen_value: Generate<arbitrary::Result<RustValueNonGeneric>>,
}

pub(crate) struct RustValueNonGeneric(Cow<'static, str>);

impl From<proc_macro2::Literal> for RustValueNonGeneric {
    fn from(value: proc_macro2::Literal) -> Self {
        Self(value.to_string().into())
    }
}

impl From<RustValueNonGeneric> for RustValue {
    fn from(value: RustValueNonGeneric) -> Self {
        Self::from_code(value.0)
    }
}

enum Generate<V> {
    Fn(fn(&mut arbitrary::Unstructured<'_>) -> V),
    Box(Box<dyn Fn(&mut arbitrary::Unstructured<'_>) -> V>),
}
