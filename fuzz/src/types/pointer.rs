use typed_quote::IntoTokens;

use crate::{
    program::ProgramContext,
    utils::impl_many,
    values::{Value, ValueNotFromInput, ValueOfArc, ValueOfBox, ValueOfRc},
};

use super::{TypeOfArc, TypeOfBox, TypeOfRc};

impl_many!({
    {
        {
            use TypeOfBox as POINTER_TYPE;
            use ValueOfBox as POINTER_VALUE;
            fn pointer_value_to_program<'a, V: Value>(
                val: &'a V,
                ctx: &mut ProgramContext,
            ) -> impl use<'a, V> + IntoTokens {
                val.box_value_to_program(ctx)
            }
        }
        {
            use TypeOfRc as POINTER_TYPE;
            use ValueOfRc as POINTER_VALUE;
            fn pointer_value_to_program<'a, V: Value>(
                val: &'a V,
                ctx: &mut ProgramContext,
            ) -> impl use<'a, V> + IntoTokens {
                val.rc_value_to_program(ctx)
            }
        }
        {
            use TypeOfArc as POINTER_TYPE;
            use ValueOfArc as POINTER_VALUE;
            fn pointer_value_to_program<'a, V: Value>(
                val: &'a V,
                ctx: &mut ProgramContext,
            ) -> impl use<'a, V> + IntoTokens {
                val.arc_value_to_program(ctx)
            }
        }
    }

    impl<V: Value> Value for POINTER_VALUE<V> {
        type Type = POINTER_TYPE<V::Type>;
        fn ty(&self) -> Self::Type {
            POINTER_TYPE(self.0.ty())
        }
        fn arbitrary_value_of_type(
            ty: &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            V::arbitrary_value_of_type(&ty.0, u).map(POINTER_VALUE)
        }
        fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
            self.0.value_to_serde(ctx)
        }
        fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
            pointer_value_to_program(&self.0, ctx)
        }
    }
});

impl<V: ValueNotFromInput> ValueNotFromInput for ValueOfBox<V> {
    fn is_unreachable(&self) -> bool {
        V::is_unreachable(&self.0)
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.box_value_not_from_input_to_into_tokens()
    }
}

impl<V: ValueNotFromInput> ValueNotFromInput for ValueOfRc<V> {
    fn is_unreachable(&self) -> bool {
        V::is_unreachable(&self.0)
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.rc_value_not_from_input_to_into_tokens()
    }
}

impl<V: ValueNotFromInput> ValueNotFromInput for ValueOfArc<V> {
    fn is_unreachable(&self) -> bool {
        V::is_unreachable(&self.0)
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.arc_value_not_from_input_to_into_tokens()
    }
}
