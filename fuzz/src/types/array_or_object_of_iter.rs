use typed_quote::{IntoTokens, quote};

use crate::{
    utils::impl_many,
    values::{Value, ValueNotFromInput},
};

use super::{CJsonArrayOfIter, CJsonObjectOfIter, DynTokens};

impl_many!({
    {
        {
            use CJsonArrayOfIter as OF_ITER;
            const WRAP_INNER_TYPE: DynTokens = &quote!(::cjson::values::ArrayOfIter);
        }
        {
            use CJsonObjectOfIter as OF_ITER;
            const WRAP_INNER_TYPE: DynTokens = &quote!(::cjson::values::ObjectOfIter);
        }
    }

    impl OF_ITER<()> {
        pub(crate) const WRAP_INNER_TYPE: DynTokens = WRAP_INNER_TYPE;
    }

    impl<T: Value> Value for OF_ITER<T> {
        type Type = OF_ITER<T::Type>;

        fn ty(&self) -> Self::Type {
            OF_ITER(self.0.ty())
        }

        fn arbitrary_value_of_type(
            OF_ITER(ty_inner): &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            let inner = T::arbitrary_value_of_type(ty_inner, u)?;
            Ok(Self(inner))
        }

        fn value_to_serde(
            &self,
            ctx: &mut crate::program::ProgramContext,
        ) -> impl use<'_, T> + IntoTokens {
            let inner = self.0.value_to_serde(ctx);
            quote!( #WRAP_INNER_TYPE(#inner) )
        }

        fn value_to_program(
            &self,
            ctx: &mut crate::program::ProgramContext,
        ) -> impl use<'_, T> + IntoTokens {
            let inner = self.0.value_to_program(ctx);
            quote!( #WRAP_INNER_TYPE(#inner) )
        }
    }

    impl<T: ValueNotFromInput> ValueNotFromInput for OF_ITER<T> {
        fn is_unreachable(&self) -> bool {
            self.0.is_unreachable()
        }
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let inner = self.0.value_not_from_input_to_into_tokens();
            quote!( #WRAP_INNER_TYPE(#inner) )
        }
    }
});
