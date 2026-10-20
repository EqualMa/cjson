use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    types::{Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized, TypeSized},
    values::{Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct TypeOfBool;

impl Value for bool {
    type Type = TypeOfBool;

    fn ty(&self) -> Self::Type {
        TypeOfBool
    }

    fn arbitrary_value_of_type(
        TypeOfBool {}: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Self::arbitrary(u)
    }

    fn value_to_serde(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.value_to_program(ctx)
    }

    crate::values::impl_pointer_value_to_program! {'_}
}

impl ValueSized for bool {
    type TypeSized = Self::Type;
    fn value_to_program(
        &self,
        _: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.value_not_from_input_to_into_tokens()
    }
}

impl ValueNotFromInput for bool {
    type TypeNonGeneric = Self::Type;
    fn is_unreachable(&self) -> bool {
        false
    }
    crate::values::impl_pointer_value_not_from_input_to_into_tokens! {}
}
impl ValueNotFromInputSized for bool {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        if *self {
            quote!(true).as_ident()
        } else {
            quote!(false).as_ident()
        }
    }
}

impl Type for TypeOfBool {
    crate::types::impl_type_for_non_generic! {}
    crate::types::impl_type_for_sized! {}
}

impl TypeSized for TypeOfBool {
    type NonGenericSized = Self::NonGeneric;
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
}

impl TypeNonGenericIntoTypeWithInto for TypeOfBool {}

impl TypeNonGeneric for TypeOfBool {
    type ValueNotFromInput = bool;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        quote!(bool)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl TypeNonGenericSized for TypeOfBool {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}
