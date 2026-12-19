use typed_quote::{IntoTokens, quote};

use crate::{
    types::Type,
    utils::impl_many,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, impl_pointer_value_not_from_input_to_into_tokens,
        impl_pointer_value_to_program,
    },
};

use super::{CJsonArrayOfIter, CJsonObjectOfIter, DynTokens};

impl_many!({
    {
        {
            use CJsonArrayOfIter as OF_ITER;
            const WRAP_INNER_TYPE: DynTokens = &quote!(::cjson::values::ArrayOfIter);
            const WRAP_SERDE: DynTokens = &quote!(::cjson_fuzz_tests::fake_iter::FakeArrayIter);
        }
        {
            use CJsonObjectOfIter as OF_ITER;
            const WRAP_INNER_TYPE: DynTokens = &quote!(::cjson::values::ObjectOfIter);
            const WRAP_SERDE: DynTokens = &quote!(::cjson_fuzz_tests::fake_iter::FakeObjectIter);
        }
    }

    impl OF_ITER<()> {
        pub(crate) const WRAP_INNER_TYPE: DynTokens = WRAP_INNER_TYPE;
    }

    pub(crate) struct WrapValueToProgram<T>(T);

    impl<T: ValueInProgramSized> ValueInProgram for WrapValueToProgram<T> {
        fn ty(&self) -> impl IntoTokens {
            use super::WrapInnerType as _;
            let ty_inner = self.0.ty();
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }

        crate::values::impl_to_expr_of_pointer! {}

        fn to_serde_expr(&self) -> impl IntoTokens {
            let inner = self.0.to_serde_expr();
            quote!( #WRAP_INNER_TYPE(#WRAP_SERDE(#inner)) )
        }

        type TypeNonGeneric = OF_ITER<T::TypeNonGeneric>;

        fn generate_sample_inputs(
            &self,
            OF_ITER(ty): &Self::TypeNonGeneric,
            g: crate::program::GeneratingSampleInputs<'_>,
        ) -> mutatis::Result<()> {
            self.0.generate_sample_inputs(ty, g)
        }
    }

    impl<T: ValueInProgramSized> ValueInProgramSized for WrapValueToProgram<T> {
        fn to_expr(&self) -> impl IntoTokens {
            let inner = self.0.to_expr();
            quote!( #WRAP_INNER_TYPE(#inner) )
        }
    }

    // currently Sized is required
    impl<T: ValueSized> Value for OF_ITER<T> {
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

        fn generate_value_of_type(
            OF_ITER(ty_inner): &Self::Type,
            limit: &mut crate::default_mutator::Limit,
            cx: &mut mutatis::Context,
        ) -> mutatis::Result<Self> {
            T::generate_value_of_type(ty_inner, limit, cx).map(Self)
        }

        fn mutate_without_mutating_type(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
        ) -> mutatis::Result<()> {
            self.0.mutate_without_mutating_type(limit, mutations)
        }

        impl_pointer_value_to_program! {'_, T}
    }

    impl<T: ValueSized> ValueSized for OF_ITER<T> {
        type TypeSized = Self::Type;
        fn value_sized_to_program<'a, 'b>(
            &'a self,
            ty: &'a <Self::Type as super::Type>::TypeToProgram<'b>,
            ctx: crate::program::ProgramContext<'_, '_>,
        ) -> impl use<'a, 'b, T>
        + ValueInProgramSized<TypeNonGeneric = OF_ITER<<T::Type as Type>::NonGeneric>> {
            let ty = &ty.0;
            WrapValueToProgram(self.0.value_sized_to_program(ty, ctx))
        }
    }

    impl<T: ValueNotFromInputSized> ValueNotFromInput for OF_ITER<T> {
        type TypeNonGeneric = OF_ITER<T::TypeNonGeneric>;
        fn is_unreachable(&self) -> bool {
            self.0.is_unreachable()
        }

        impl_pointer_value_not_from_input_to_into_tokens! {}
    }

    impl<T: ValueNotFromInputSized> ValueNotFromInputSized for OF_ITER<T> {
        type TypeNonGenericSized = Self::TypeNonGeneric;
        fn value_not_from_input_sized_to_program(
            &self,
        ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
            WrapValueToProgram(self.0.value_not_from_input_sized_to_program())
        }
    }
});
