use arbitrary::Arbitrary;
use mutatis::{Generate, Mutate};
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    default_mutator::{DefaultMutateWithNoLimit, GenerateWithNoLimit, MutateWithNoLimit},
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized,
        TypeNonGenericToProgram, TypeNonGenericToProgramFn, TypeSized,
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
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct TypeOfBool;

impl TypeOfBool {
    fn to_ts(&self) -> TokenStream {
        quote!(bool).into_token_stream2()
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
        _: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        <Self as mutatis::DefaultMutate>::DefaultMutate::default().generate(cx)
    }

    fn mutate_without_mutating_type(
        &mut self,
        _: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        <Self as mutatis::DefaultMutate>::DefaultMutate::default().mutate(mutations, self)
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
    type TypeToProgram<'a>
        = TypeNonGenericToProgramFn<'a, Self>
    where
        Self: 'a;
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
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        TypeNonGenericToProgram(self, Self::to_ts)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl TypeNonGenericSized for TypeOfBool {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

impl MutateWithNoLimit for TypeOfBoolMutator {}
impl GenerateWithNoLimit for TypeOfBoolMutator {}
impl DefaultMutateWithNoLimit for TypeOfBool {}

impl MutateWithNoLimit for ::mutatis::mutators::Bool {}
impl GenerateWithNoLimit for ::mutatis::mutators::Bool {}
impl DefaultMutateWithNoLimit for bool {}
