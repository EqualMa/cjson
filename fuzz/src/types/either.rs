use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    program::{ConcreteTypes, ProgramContext},
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized},
    utils::impl_many,
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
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

    impl<T: TypeSized> Type for EITHER<T> {
        type NonGeneric = EITHER<T::NonGeneric>;
        type ValueMaybeFromInput = VALUE_EITHER<T::ValueMaybeFromInput>;
        fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
            let Self { ty_a, ty_b } = self;
            let ty_a = ty_a.type_to_program(ctx);
            let ty_b = ty_b.type_to_program(ctx);
            quote!(#PATH_EITHER<#ty_a, #ty_b>)
        }
        fn get_concrete_type_in<'a>(
            &'a self,
            cts: &'a ConcreteTypes,
        ) -> std::borrow::Cow<'a, Self::NonGeneric> {
            let Self { ty_a, ty_b } = self;
            let ty_a = ty_a.get_concrete_type_in(cts).into_owned();
            let ty_b = ty_b.get_concrete_type_in(cts).into_owned();
            std::borrow::Cow::Owned(EITHER { ty_a, ty_b })
        }
        impl_type_for_sized! {}
    }

    impl<T: TypeSized> TypeSized for EITHER<T> {
        type NonGenericSized = Self::NonGeneric;
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    }

    impl<T: TypeNonGenericSized> TypeNonGeneric for EITHER<T> {
        type ValueNotFromInput = VALUE_EITHER<T::ValueNotFromInput>;
        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let Self { ty_a, ty_b } = self;
            let ty_a = ty_a.type_non_generic_to_into_tokens();
            let ty_b = ty_b.type_non_generic_to_into_tokens();
            quote!(#PATH_EITHER<#ty_a, #ty_b>)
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
        fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
            self.to_code(ctx, T::value_to_serde)
        }

        impl_pointer_value_to_program! {'_, T}
    }

    impl<T: ValueSized> ValueSized for VALUE_EITHER<T> {
        type TypeSized = Self::Type;
        fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
            self.to_code(ctx, T::value_to_program)
        }
    }

    impl<T: ValueSized> VALUE_EITHER<T> {
        fn to_code<'a, TS: IntoTokens, F: FnOnce(&'a T, &mut ProgramContext) -> TS>(
            &'a self,
            ctx: &mut ProgramContext,
            map_val: F,
        ) -> impl use<'a, T, TS, F> + IntoTokens {
            let Self {
                ty_other,
                val,
                is_a,
            } = self;

            let ty_other = ty_other.type_to_program(ctx);
            let generics = if *is_a {
                typed_quote::Either::A(quote!( _, #ty_other ))
            } else {
                typed_quote::Either::B(quote!( #ty_other, _ ))
            };

            let variant = if *is_a { VAR_A } else { VAR_B };

            let val = map_val(val, ctx);

            quote!(#PATH_EITHER::#variant::<#generics>(#val))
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
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let Self {
                ty_other,
                val,
                is_a,
            } = self;

            let ty_other = ty_other.type_non_generic_to_into_tokens();
            let generics = if *is_a {
                typed_quote::Either::A(quote!( _, #ty_other ))
            } else {
                typed_quote::Either::B(quote!( #ty_other, _ ))
            };

            let variant = if *is_a { VAR_A } else { VAR_B };

            let val = val.value_not_from_input_to_into_tokens();

            quote!(#PATH_EITHER::#variant::<#generics>(#val))
        }
    }
});
