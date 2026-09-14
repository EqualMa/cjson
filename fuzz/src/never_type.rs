use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    common_traits::CommonTraits,
    program::ProgramContext,
    types::{Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, impl_type_for_non_generic},
    value_from_input::NeverValueFromInput,
    values::{Value, ValueNotFromInput},
};

pub(crate) trait DefineNeverType: 'static + CommonTraits {
    fn paren_panic_args(&self) -> impl IntoTokens;
    fn ty(&self) -> impl IntoTokens;
}

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "T: DefineNeverType")]
pub(crate) struct NeverType<T: DefineNeverType>(pub T);

impl<T: DefineNeverType> Type for NeverType<T> {
    type NonGeneric = Self;
    type ValueMaybeFromInput = NeverValueFromInput<T>;

    impl_type_for_non_generic! {fn(T)}
}

impl<T: DefineNeverType> TypeNonGenericIntoTypeWithInto for NeverType<T> {}
impl<T: DefineNeverType> TypeNonGeneric for NeverType<T> {
    type ValueNotFromInput = PanicAsNever<T>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        self.0.ty()
    }
}

#[derive(Debug, Clone, Copy, Arbitrary)]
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

    fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        self.value_not_from_input_to_into_tokens()
    }
}

impl<T: DefineNeverType> ValueNotFromInput for PanicAsNever<T> {
    fn is_unreachable(&self) -> bool {
        true
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let paren_panic_args = self.0.paren_panic_args();
        let ty = self.0.ty();
        quote!( panic! #paren_panic_args as #ty )
    }
}
