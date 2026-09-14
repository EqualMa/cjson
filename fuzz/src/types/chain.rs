use typed_quote::{IntoTokens, quote};

use crate::{
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType},
    utils::impl_many,
    values::{Value, ValueNotFromInput, ValueTopLevelMaybeFromInput},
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

    impl<T: Type> Type for CHAIN<T> {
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
    }

    impl<T: TypeNonGeneric> TypeNonGeneric for CHAIN<T> {
        type ValueNotFromInput = CHAIN<T::ValueNotFromInput>;

        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.type_non_generic_to_into_tokens();
            let b = b.type_non_generic_to_into_tokens();
            quote!(#p<#a, #b>)
        }
    }

    impl<TS: TypeNonGenericIntoType<TT>, TT: Type<NonGeneric = TS>>
        TypeNonGenericIntoType<CHAIN<TT>> for CHAIN<TS>
    {
        fn type_non_generic_into_type(self) -> CHAIN<TT> {
            CHAIN(
                self.0.type_non_generic_into_type(),
                self.1.type_non_generic_into_type(),
            )
        }
    }

    impl<V: Value> Value for CHAIN<V> {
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

    impl<V: ValueNotFromInput> ValueNotFromInput for CHAIN<V> {
        fn is_unreachable(&self) -> bool {
            self.0.is_unreachable() || self.1.is_unreachable()
        }
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let p = type_path();
            let Self(a, b) = self;
            let a = a.value_not_from_input_to_into_tokens();
            let b = b.value_not_from_input_to_into_tokens();
            quote!( #p(#a, #b) )
        }
    }
});
