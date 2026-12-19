use typed_quote::{IntoTokens, quote};

use crate::{
    default_mutator::{DefaultMutateWithLimit, GenerateWithLimit, MutateWithLimit},
    types::{
        Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized,
    },
    utils::impl_many,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, ValueTopLevelMaybeFromInput, impl_pointer_value_not_from_input_to_into_tokens,
        impl_pointer_value_to_program,
    },
};

impl_many!({
    {
        {
            use super::CJsonChainArray as CHAIN;
            fn type_path() -> impl IntoTokens {
                quote!(::cjson::values::ChainArray)
            }
        }
        {
            use super::CJsonChainObject as CHAIN;
            fn type_path() -> impl IntoTokens {
                quote!(::cjson::values::ChainObject)
            }
        }
        {
            use super::CJsonChainString as CHAIN;
            fn type_path() -> impl IntoTokens {
                quote!(::cjson::values::ChainString)
            }
        }
    }

    impl<T: DefaultMutateWithLimit> DefaultMutateWithLimit for CHAIN<T> {
        type DefaultMutateWithLimit = ChainMutator<T::DefaultMutateWithLimit>;
    }

    #[derive(Default)]
    pub(crate) struct ChainMutator<M>(M, M);

    impl<M: MutateWithLimit<T>, T> MutateWithLimit<CHAIN<T>> for ChainMutator<M> {
        fn mutate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut CHAIN<T>,
        ) -> mutatis::Result<()> {
            () = self.0.mutate_with_limit(limit, mutations, &mut value.0)?;
            () = self.1.mutate_with_limit(limit, mutations, &mut value.1)?;
            Ok(())
        }
        fn mutation_count_with_limit(
            &self,
            limit: &crate::default_mutator::Limit,
            value: &CHAIN<T>,
            shrink: bool,
        ) -> Option<u32> {
            let mut n = 0;
            n += self.0.mutation_count_with_limit(limit, &value.0, shrink)?;
            n += self.1.mutation_count_with_limit(limit, &value.1, shrink)?;
            Some(n)
        }
    }

    impl<M: GenerateWithLimit<T>, T> GenerateWithLimit<CHAIN<T>> for ChainMutator<M> {
        fn generate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            context: &mut mutatis::Context,
        ) -> mutatis::Result<CHAIN<T>> {
            Ok(CHAIN {
                0: self.0.generate_with_limit(limit, context)?,
                1: self.1.generate_with_limit(limit, context)?,
            })
        }
    }

    pub(crate) struct ChainTypeToProgram<T>(T, T);

    impl<T: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>> TypeInProgram
        for ChainTypeToProgram<T>
    {
        type TypeNonGeneric = CHAIN<T::TypeNonGeneric>;
        fn to_ty(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.to_ty();
            let b = b.to_ty();
            quote!(#p<#a, #b>)
        }
        fn generate_sample_inputs<'a, 'g>(
            &'a self,
            mut g: crate::program::GeneratingSampleInputs<'g>,
        ) -> mutatis::Result<super::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
            let Self(a, b) = self;
            let a = a.generate_sample_inputs(g.as_mut())?.into_owned();
            let b = b.generate_sample_inputs(g.as_mut())?.into_owned();
            Ok(CHAIN(a, b).into())
        }
    }

    impl<T: TypeSized> Type for CHAIN<T> {
        type NonGeneric = CHAIN<T::NonGeneric>;
        type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<CHAIN<T::ValueMaybeFromInput>>;
        type TypeToProgram<'a>
            = ChainTypeToProgram<T::TypeToProgram<'a>>
        where
            Self: 'a;
        fn type_to_program(
            &self,
            mut ctx: crate::program::ProgramContext<'_, '_>,
        ) -> Self::TypeToProgram<'_> {
            ChainTypeToProgram(
                self.0.type_to_program(ctx.as_mut()),
                self.1.type_to_program(ctx.as_mut()),
            )
        }
        impl_type_for_sized! {}
    }

    impl<T: TypeSized> TypeSized for CHAIN<T> {
        type NonGenericSized = Self::NonGeneric;
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    }

    impl<T: TypeNonGenericSized> TypeNonGeneric for CHAIN<T> {
        type ValueNotFromInput = CHAIN<T::ValueNotFromInput>;

        fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
            ChainTypeToProgram(
                self.0.type_non_generic_to_program(),
                self.1.type_non_generic_to_program(),
            )
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl<T: TypeNonGenericSized> TypeNonGenericSized for CHAIN<T> {
        type ValueNotFromInputSized = Self::ValueNotFromInput;
    }

    impl<TT: TypeSized> TypeNonGenericIntoType<CHAIN<TT>> for CHAIN<TT::NonGeneric> {
        fn type_non_generic_into_type(self) -> CHAIN<TT> {
            CHAIN(
                self.0.type_non_generic_into_type(),
                self.1.type_non_generic_into_type(),
            )
        }
    }

    pub(crate) struct ChainValueToProgram<T>(T, T);

    impl<T: ValueInProgramSized> ValueInProgram for ChainValueToProgram<T> {
        fn ty(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.ty();
            let b = b.ty();
            quote!(#p<#a, #b>)
        }
        crate::values::impl_to_expr_of_pointer! {}
        fn to_serde_expr(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.to_serde_expr();
            let b = b.to_serde_expr();
            quote!( #p(#a, #b) )
        }
        type TypeNonGeneric = CHAIN<T::TypeNonGeneric>;
        fn generate_sample_inputs(
            &self,
            CHAIN(ty_a, ty_b): &Self::TypeNonGeneric,
            mut g: crate::program::GeneratingSampleInputs<'_>,
        ) -> mutatis::Result<()> {
            () = self.0.generate_sample_inputs(ty_a, g.as_mut())?;
            () = self.1.generate_sample_inputs(ty_b, g.as_mut())?;
            Ok(())
        }
    }

    impl<T: ValueInProgramSized> ValueInProgramSized for ChainValueToProgram<T> {
        fn to_expr(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.to_expr();
            let b = b.to_expr();
            quote!( #p(#a, #b) )
        }
    }

    // currently requires Sized
    impl<V: ValueSized> Value for CHAIN<V> {
        type Type = CHAIN<V::Type>;
        fn ty(&self) -> Self::Type {
            let Self(a, b) = self;
            let a = a.ty();
            let b = b.ty();
            CHAIN(a, b)
        }

        fn arbitrary_value_of_type(
            CHAIN(a, b): &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            let a = V::arbitrary_value_of_type(a, u)?;
            let b = V::arbitrary_value_of_type(b, u)?;
            Ok(CHAIN(a, b))
        }

        fn generate_value_of_type(
            CHAIN(a, b): &Self::Type,
            limit: &mut crate::default_mutator::Limit,
            cx: &mut mutatis::Context,
        ) -> mutatis::Result<Self> {
            let a = V::generate_value_of_type(a, limit, cx)?;
            let b = V::generate_value_of_type(b, limit, cx)?;
            Ok(CHAIN(a, b))
        }

        fn mutate_without_mutating_type(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
        ) -> mutatis::Result<()> {
            () = self.0.mutate_without_mutating_type(limit, mutations)?;
            () = self.1.mutate_without_mutating_type(limit, mutations)?;
            Ok(())
        }

        impl_pointer_value_to_program! {'_, V}
    }

    impl<V: ValueSized> ValueSized for CHAIN<V> {
        type TypeSized = Self::Type;
        fn value_sized_to_program<'a, 'b>(
            &'a self,
            ChainTypeToProgram(ty_a, ty_b): &'a <Self::Type as Type>::TypeToProgram<'b>,
            mut ctx: crate::program::ProgramContext<'_, '_>,
        ) -> impl use<'a, 'b, V>
        + ValueInProgramSized<TypeNonGeneric = CHAIN<<V::Type as Type>::NonGeneric>> {
            ChainValueToProgram(
                self.0.value_sized_to_program(ty_a, ctx.as_mut()),
                self.1.value_sized_to_program(ty_b, ctx.as_mut()),
            )
        }
    }

    impl<V: ValueNotFromInputSized> ValueNotFromInput for CHAIN<V> {
        type TypeNonGeneric = CHAIN<V::TypeNonGeneric>;
        fn is_unreachable(&self) -> bool {
            self.0.is_unreachable() || self.1.is_unreachable()
        }
        impl_pointer_value_not_from_input_to_into_tokens! {}
    }

    impl<V: ValueNotFromInputSized> ValueNotFromInputSized for CHAIN<V> {
        type TypeNonGenericSized = Self::TypeNonGeneric;
        fn value_not_from_input_sized_to_program(
            &self,
        ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
            ChainValueToProgram(
                self.0.value_not_from_input_sized_to_program(),
                self.1.value_not_from_input_sized_to_program(),
            )
        }
    }
});
