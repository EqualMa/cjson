use typed_quote::{IntoTokens, quote};

use crate::{
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized},
    utils::impl_many,
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized, ValueTopLevelMaybeFromInput,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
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

    impl<T: TypeSized> Type for CHAIN<T> {
        type NonGeneric = CHAIN<T::NonGeneric>;
        type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<CHAIN<T::ValueMaybeFromInput>>;
        fn type_to_program(
            &self,
            ctx: &mut crate::program::ProgramContext,
        ) -> impl use<'_, T> + IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.type_to_program(ctx);
            let b = b.type_to_program(ctx);
            quote!(#p<#a, #b>)
        }
        fn get_concrete_type_in<'a>(
            &'a self,
            cts: &'a crate::program::ConcreteTypes,
        ) -> std::borrow::Cow<'a, Self::NonGeneric> {
            let Self(a, b) = self;
            let a = a.get_concrete_type_in(cts).into_owned();
            let b = b.get_concrete_type_in(cts).into_owned();
            std::borrow::Cow::Owned(CHAIN(a, b))
        }
        impl_type_for_sized! {}
    }

    impl<T: TypeSized> TypeSized for CHAIN<T> {
        type NonGenericSized = Self::NonGeneric;
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    }

    impl<T: TypeNonGenericSized> TypeNonGeneric for CHAIN<T> {
        type ValueNotFromInput = CHAIN<T::ValueNotFromInput>;

        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.type_non_generic_to_into_tokens();
            let b = b.type_non_generic_to_into_tokens();
            quote!(#p<#a, #b>)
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

        fn value_to_serde(
            &self,
            ctx: &mut crate::program::ProgramContext,
        ) -> impl use<'_, V> + IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.value_to_serde(ctx);
            let b = b.value_to_serde(ctx);
            quote!( #p(#a, #b) )
        }

        impl_pointer_value_to_program! {'_, V}
    }

    impl<V: ValueSized> ValueSized for CHAIN<V> {
        type TypeSized = Self::Type;
        fn value_to_program(
            &self,
            ctx: &mut crate::program::ProgramContext,
        ) -> impl use<'_, V> + IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.value_to_program(ctx);
            let b = b.value_to_program(ctx);
            quote!( #p(#a, #b) )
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
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.value_not_from_input_to_into_tokens();
            let b = b.value_not_from_input_to_into_tokens();
            quote!( #p(#a, #b) )
        }
    }
});
