use arbitrary::Arbitrary;
use mutatis::Generate;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized,
        TypeNonGenericToProgram, TypeSized,
    },
    values::{
        Value, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueNotFromInputSizedToProgram, ValueSized,
    },
};

#[derive(
    Debug,
    Clone,
    Copy,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct TypeOfBool;

impl TypeOfBool {
    fn to_ts(&self) -> impl IntoTokens + ToTokens {
        quote!(bool)
    }
}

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

    fn generate_value_of_type(
        TypeOfBool {}: &Self::Type,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Self::DefaultMutate::default().generate(cx)
    }

    crate::values::impl_pointer_value_to_program! {'_}
}

impl ValueSized for bool {
    type TypeSized = Self::Type;
    fn value_sized_to_program(
        &self,
        _: ProgramContext<'_, '_>,
    ) -> impl use<'_> + ValueInProgramSized {
        self.value_not_from_input_sized_to_program()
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
    fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
        let ts = if *self {
            quote!(true).as_ident()
        } else {
            quote!(false).as_ident()
        };
        ValueNotFromInputSizedToProgram::new(TypeOfBool.to_ts(), ts)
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
    fn type_non_generic_to_program(
        &self,
    ) -> impl crate::types::TypeInProgram<TypeNonGeneric = Self> {
        TypeNonGenericToProgram(self, Self::to_ts)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl TypeNonGenericSized for TypeOfBool {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}
