use std::marker::PhantomData;

use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    default_mutator::{DefaultMutateWithLimit, GenerateWithLimit, MutateWithLimit},
    program::ProgramContext,
    simple_enum::impl_mutate_for_simple_enum,
    types::{
        GeneratedGenericType, Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType,
        TypeNonGenericSized, TypeSized,
    },
    utils::{impl_many, my_cow::MyCow},
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, impl_pointer_value_not_from_input_to_into_tokens,
        impl_pointer_value_to_program,
    },
};

impl_many!({
    {
        {
            use super::CJsonEither as EITHER;
            use crate::values::ValueOfCJsonEither as VALUE_EITHER;
            const PATH_EITHER: &'static dyn ToTokens = &quote!(::cjson::values::Either);
            const VAR_A: &'static dyn ToTokens = &quote!(A);
            const VAR_B: &'static dyn ToTokens = &quote!(B);
        }
        {
            use super::ExternEither as EITHER;
            use crate::values::ValueOfExternEither as VALUE_EITHER;
            const PATH_EITHER: &'static dyn ToTokens = &quote!(::either::Either);
            const VAR_A: &'static dyn ToTokens = &quote!(Left);
            const VAR_B: &'static dyn ToTokens = &quote!(Right);
        }
    }

    impl<T: DefaultMutateWithLimit> DefaultMutateWithLimit for EITHER<T> {
        type DefaultMutateWithLimit = EitherTypeMutator<T::DefaultMutateWithLimit>;
    }

    #[derive(Default)]
    pub(crate) struct EitherTypeMutator<M> {
        ty_a: M,
        ty_b: M,
    }

    impl<M: MutateWithLimit<T>, T> MutateWithLimit<EITHER<T>> for EitherTypeMutator<M> {
        fn mutate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut EITHER<T>,
        ) -> mutatis::Result<()> {
            () = self
                .ty_a
                .mutate_with_limit(limit, mutations, &mut value.ty_a)?;
            () = self
                .ty_b
                .mutate_with_limit(limit, mutations, &mut value.ty_b)?;
            Ok(())
        }
        fn mutation_count_with_limit(
            &self,
            limit: &crate::default_mutator::Limit,
            value: &EITHER<T>,
            shrink: bool,
        ) -> Option<u32> {
            let mut n = 0;
            n += self
                .ty_a
                .mutation_count_with_limit(limit, &value.ty_a, shrink)?;
            n += self
                .ty_b
                .mutation_count_with_limit(limit, &value.ty_b, shrink)?;
            Some(n)
        }
    }

    impl<M: GenerateWithLimit<T>, T> GenerateWithLimit<EITHER<T>> for EitherTypeMutator<M> {
        fn generate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            context: &mut mutatis::Context,
        ) -> mutatis::Result<EITHER<T>> {
            Ok(EITHER {
                ty_a: self.ty_a.generate_with_limit(limit, context)?,
                ty_b: self.ty_b.generate_with_limit(limit, context)?,
            })
        }
    }

    impl_mutate_for_simple_enum!({
        pub(crate) struct VALUE_EITHER {
            ty_other: <V as Value>::Type,
            val: V,
            is_a: bool,
        }

        impl_generics![V: ValueSized];
        type_generics![V];
    });

    pub(crate) struct EitherTypeToProgram<T, TNG> {
        a: T,
        b: T,
        _type_non_generic: PhantomData<TNG>,
    }

    impl<T: TypeInProgram<TypeNonGeneric = TNG>, TNG: TypeNonGenericSized> TypeInProgram
        for EitherTypeToProgram<T, TNG>
    {
        fn to_ty(&self) -> impl IntoTokens {
            let Self {
                a,
                b,
                _type_non_generic: _,
            } = self;
            let ty_a = a.to_ty();
            let ty_b = b.to_ty();
            quote!(#PATH_EITHER<#ty_a, #ty_b>)
        }

        type TypeNonGeneric = EITHER<TNG>;

        fn generate_sample_inputs<'a, 'g>(
            &'a self,
            mut g: crate::program::GeneratingSampleInputs<'g>,
        ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
            let ty_a = self.a.generate_sample_inputs(g.as_mut())?.into_owned();
            let ty_b = self.b.generate_sample_inputs(g.as_mut())?.into_owned();

            Ok(GeneratedGenericType::Owned(EITHER { ty_a, ty_b }))
        }
    }

    impl<T: TypeSized> Type for EITHER<T> {
        type NonGeneric = EITHER<T::NonGeneric>;
        type ValueMaybeFromInput = VALUE_EITHER<T::ValueMaybeFromInput>;
        type TypeToProgram<'a>
            = EitherTypeToProgram<T::TypeToProgram<'a>, T::NonGenericSized>
        where
            Self: 'a;
        fn type_to_program(&self, mut ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
            EitherTypeToProgram::<_, T::NonGenericSized> {
                a: self.ty_a.type_to_program(ctx.as_mut()),
                b: self.ty_b.type_to_program(ctx.as_mut()),
                _type_non_generic: PhantomData,
            }
        }
        impl_type_for_sized! {}
    }

    impl<T: TypeSized> TypeSized for EITHER<T> {
        type NonGenericSized = Self::NonGeneric;
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    }

    impl<T: TypeNonGenericSized> TypeNonGeneric for EITHER<T> {
        type ValueNotFromInput = VALUE_EITHER<T::ValueNotFromInput>;
        fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
            EitherTypeToProgram {
                a: self.ty_a.type_non_generic_to_program(),
                b: self.ty_b.type_non_generic_to_program(),
                _type_non_generic: PhantomData,
            }
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl<T: TypeNonGenericSized> TypeNonGenericSized for EITHER<T> {
        type ValueNotFromInputSized = Self::ValueNotFromInput;
    }

    impl<TT: TypeSized> TypeNonGenericIntoType<EITHER<TT>> for EITHER<TT::NonGeneric> {
        fn type_non_generic_into_type(self) -> EITHER<TT> {
            let Self { ty_a, ty_b } = self;
            EITHER {
                ty_a: ty_a.type_non_generic_into_type(),
                ty_b: ty_b.type_non_generic_into_type(),
            }
        }
    }

    pub(crate) struct EitherValueToProgram<T, V> {
        pub(crate) ty_other: T,
        pub(crate) val: V,
        pub(crate) is_a: bool,
    }

    impl<T: TypeInProgram, V: ValueInProgramSized> ValueInProgram for EitherValueToProgram<T, V> {
        fn ty(&self) -> impl IntoTokens {
            let Self {
                ty_other,
                val,
                is_a,
            } = self;
            let ty_other = ty_other.to_ty();
            let ty_val = val.ty();

            let tys = if *is_a {
                typed_quote::Either::A(quote!( #ty_val, #ty_other ))
            } else {
                typed_quote::Either::B(quote!( #ty_other, #ty_val ))
            };
            quote!(#PATH_EITHER<#tys>)
        }

        crate::values::impl_to_expr_of_pointer! {}

        fn to_serde_expr(&self) -> impl IntoTokens {
            self.to_code(V::to_serde_expr)
        }

        type TypeNonGeneric = EITHER<V::TypeNonGeneric>;
        fn generate_sample_inputs(
            &self,
            EITHER { ty_a, ty_b }: &Self::TypeNonGeneric,
            g: crate::program::GeneratingSampleInputs<'_>,
        ) -> mutatis::Result<()> {
            let ty_this = if self.is_a { ty_a } else { ty_b };
            () = self.val.generate_sample_inputs(ty_this, g)?;
            Ok(())
        }
    }

    impl<T: TypeInProgram, V: ValueInProgramSized> ValueInProgramSized for EitherValueToProgram<T, V> {
        fn to_expr(&self) -> impl IntoTokens {
            self.to_code(V::to_expr)
        }
    }

    impl<T: TypeInProgram, V: ValueInProgramSized> EitherValueToProgram<T, V> {
        fn to_code<'a, TS: IntoTokens, F: FnOnce(&'a V) -> TS>(
            &'a self,
            map_val: F,
        ) -> impl IntoTokens {
            let Self {
                ty_other,
                val,
                is_a,
            } = self;

            let ty_other = ty_other.to_ty();
            let generics = if *is_a {
                typed_quote::Either::A(quote!( _, #ty_other ))
            } else {
                typed_quote::Either::B(quote!( #ty_other, _ ))
            };

            let variant = if *is_a { VAR_A } else { VAR_B };

            let val = map_val(val);

            quote!(#PATH_EITHER::#variant::<#generics>(#val))
        }
    }

    impl<T: ValueSized> Value for VALUE_EITHER<T> {
        type Type = EITHER<T::Type>;
        fn ty(&self) -> Self::Type {
            if self.is_a {
                EITHER {
                    ty_a: self.val.ty(),
                    ty_b: self.ty_other.clone(),
                }
            } else {
                EITHER {
                    ty_a: self.ty_other.clone(),
                    ty_b: self.val.ty(),
                }
            }
        }

        fn arbitrary_value_of_type(
            EITHER { ty_a, ty_b }: &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            let is_a = u.arbitrary()?;

            let (ty_this, ty_other) = if is_a { (ty_a, ty_b) } else { (ty_b, ty_a) };

            Ok(Self {
                ty_other: ty_other.clone(),
                val: T::arbitrary_value_of_type(ty_this, u)?,
                is_a,
            })
        }

        fn generate_value_of_type(
            EITHER { ty_a, ty_b }: &Self::Type,
            limit: &mut crate::default_mutator::Limit,
            cx: &mut mutatis::Context,
        ) -> mutatis::Result<Self> {
            let is_a = cx.rng().gen_bool();

            let (ty_this, ty_other) = if is_a { (ty_a, ty_b) } else { (ty_b, ty_a) };

            Ok(Self {
                ty_other: ty_other.clone(),
                val: T::generate_value_of_type(ty_this, limit, cx)?,
                is_a,
            })
        }

        fn mutate_without_mutating_type(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
        ) -> mutatis::Result<()> {
            if !mutations.shrink() {
                () = mutations.mutation(|cx| {
                    *self = Self {
                        ty_other: self.val.ty(),
                        val: T::generate_value_of_type(&self.ty_other, limit, cx)?,
                        is_a: !self.is_a,
                    };

                    Ok(())
                })?;
            }

            self.val.mutate_without_mutating_type(limit, mutations)
        }

        impl_pointer_value_to_program! {'_, T}
    }

    impl<T: ValueSized> ValueSized for VALUE_EITHER<T> {
        type TypeSized = Self::Type;

        fn value_sized_to_program<'a, 'b>(
            &'a self,
            ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
            ctx: ProgramContext<'_, '_>,
        ) -> impl use<'a, 'b, T>
        + ValueInProgramSized<
            TypeNonGeneric = EITHER<<T::TypeSized as TypeSized>::NonGenericSized>,
        > {
            let (ty_val, ty_other) = if self.is_a {
                (&ty.a, &ty.b)
            } else {
                (&ty.b, &ty.a)
            };

            EitherValueToProgram {
                ty_other: MyCow::Borrowed(ty_other),
                val: self.val.value_sized_to_program(ty_val, ctx),
                is_a: self.is_a,
            }
        }
    }

    impl<T: ValueNotFromInputSized> ValueNotFromInput for VALUE_EITHER<T> {
        type TypeNonGeneric = EITHER<T::TypeNonGeneric>;
        fn is_unreachable(&self) -> bool {
            self.val.is_unreachable()
        }
        impl_pointer_value_not_from_input_to_into_tokens! {}
    }
    impl<T: ValueNotFromInputSized> ValueNotFromInputSized for VALUE_EITHER<T> {
        type TypeNonGenericSized = Self::TypeNonGeneric;
        fn value_not_from_input_sized_to_program(
            &self,
        ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
            EitherValueToProgram {
                ty_other: self.ty_other.type_non_generic_to_program(),
                val: self.val.value_not_from_input_sized_to_program(),
                is_a: self.is_a,
            }
        }
    }
});
