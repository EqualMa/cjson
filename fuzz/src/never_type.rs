use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    common_traits::CommonTraits,
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized,
        TypeNonGenericToProgram, TypeNonGenericToProgramFn, TypeSized, impl_type_for_non_generic,
        impl_type_for_sized,
    },
    value_from_input::NeverValueFromInput,
    values::{
        Value, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueNotFromInputSizedToProgram, ValueSized,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

pub(crate) trait DefineNeverType:
    'static
    + CommonTraits
    + PartialEq
    + crate::default_mutator::DefaultMutateWithLimit
    + ::borsh::BorshSerialize
    + ::borsh::BorshDeserialize
{
    fn paren_panic_args(&self) -> impl IntoTokens + ToTokens;
    fn ty(&self) -> impl IntoTokens + ToTokens;
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct NeverType<T>(pub T);

impl<T: DefineNeverType> Type for NeverType<T> {
    type NonGeneric = Self;
    type ValueMaybeFromInput = NeverValueFromInput<T>;

    type TypeToProgram<'a>
        = TypeNonGenericToProgramFn<'a, Self>
    where
        Self: 'a;

    impl_type_for_non_generic! {fn(T)}
    impl_type_for_sized! {}
}

impl<T: DefineNeverType> TypeNonGenericIntoTypeWithInto for NeverType<T> {}
impl<T: DefineNeverType> TypeNonGeneric for NeverType<T> {
    type ValueNotFromInput = PanicAsNever<T>;

    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        TypeNonGenericToProgram(self, |this| this.0.ty().into_token_stream2())
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl<T: DefineNeverType> TypeSized for NeverType<T> {
    type NonGenericSized = Self::NonGeneric;
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
}
impl<T: DefineNeverType> TypeNonGenericSized for NeverType<T> {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

#[derive(
    Debug,
    Clone,
    Copy,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct PanicAsNever<T>(pub T);

impl<T: DefineNeverType> Value for PanicAsNever<T> {
    type Type = NeverType<T>;

    fn ty(&self) -> Self::Type {
        NeverType(self.0.clone())
    }

    fn arbitrary_value_of_type(
        NeverType(ty): &Self::Type,
        _: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(Self(ty.clone()))
    }

    fn generate_value_of_type(
        NeverType(ty): &Self::Type,
        _: &mut crate::default_mutator::Limit,
        _: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Ok(Self(ty.clone()))
    }

    fn mutate_without_mutating_type(
        &mut self,
        _: &mut crate::default_mutator::Limit,
        _: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        Ok(())
    }

    impl_pointer_value_to_program! {'_, T}
}

impl<T: DefineNeverType> ValueSized for PanicAsNever<T> {
    type TypeSized = Self::Type;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        _: &'a <Self::Type as Type>::TypeToProgram<'b>,
        _: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, T> + ValueInProgramSized {
        self.value_not_from_input_sized_to_program()
    }
}

impl<T: DefineNeverType> ValueNotFromInput for PanicAsNever<T> {
    type TypeNonGeneric = Self::Type;

    fn is_unreachable(&self) -> bool {
        true
    }

    impl_pointer_value_not_from_input_to_into_tokens! {}
}

impl<T: DefineNeverType> ValueNotFromInputSized for PanicAsNever<T> {
    type TypeNonGenericSized = Self::Type;
    fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
        let paren_panic_args = self.0.paren_panic_args();
        let ty = self.0.ty();
        let ty2 = self.0.ty();
        let ts = quote!( panic! #paren_panic_args as #ty );
        ValueNotFromInputSizedToProgram::new(ty2, ts)
    }
}
