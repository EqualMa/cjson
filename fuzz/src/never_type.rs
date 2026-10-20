use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    common_traits::CommonTraits,
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized, TypeSized,
        impl_type_for_non_generic, impl_type_for_sized,
    },
    value_from_input::NeverValueFromInput,
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

pub(crate) trait DefineNeverType:
    'static + CommonTraits + ::mutatis::DefaultMutate<DefaultMutate: ::mutatis::Generate<Self>>
{
    fn paren_panic_args(&self) -> impl IntoTokens;
    fn ty(&self) -> impl IntoTokens;
}

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: DefineNeverType")]
pub(crate) struct NeverType<T: DefineNeverType>(pub T);

impl<T: DefineNeverType> Type for NeverType<T> {
    type NonGeneric = Self;
    type ValueMaybeFromInput = NeverValueFromInput<T>;

    impl_type_for_non_generic! {fn(T)}
    impl_type_for_sized! {}
}

impl<T: DefineNeverType> TypeNonGenericIntoTypeWithInto for NeverType<T> {}
impl<T: DefineNeverType> TypeNonGeneric for NeverType<T> {
    type ValueNotFromInput = PanicAsNever<T>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        self.0.ty()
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

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: DefineNeverType")]
pub(crate) struct PanicAsNever<T: DefineNeverType>(pub T);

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

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        self.value_to_program(ctx)
    }

    impl_pointer_value_to_program! {'_, T}
}

impl<T: DefineNeverType> ValueSized for PanicAsNever<T> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        self.value_not_from_input_to_into_tokens()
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
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let paren_panic_args = self.0.paren_panic_args();
        let ty = self.0.ty();
        quote!( panic! #paren_panic_args as #ty )
    }
}
