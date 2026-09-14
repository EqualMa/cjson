use typed_quote::IntoTokens;

use crate::{
    types::TypeOfRef,
    values::{Value, ValueNotFromInput},
};

use super::ValueOfRef;

impl<V: Value> Value for ValueOfRef<V> {
    type Type = TypeOfRef<V::Type>;

    fn ty(&self) -> Self::Type {
        TypeOfRef(self.0.ty())
    }

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        V::arbitrary_value_of_type(&ty.0, u).map(ValueOfRef)
    }

    fn value_to_serde(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, V> + IntoTokens {
        self.0.value_to_serde(ctx)
    }

    fn value_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, V> + IntoTokens {
        self.0.ref_value_to_program(ctx)
    }
}

impl<V: ValueNotFromInput> ValueNotFromInput for ValueOfRef<V> {
    fn is_unreachable(&self) -> bool {
        self.0.is_unreachable()
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.ref_value_not_from_input_to_into_tokens()
    }
}
