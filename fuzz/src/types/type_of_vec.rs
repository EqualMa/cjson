use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized,
        impl_type_of_array::ValueOfArrayTopLevelNotFromInput,
    },
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized, ValueTopLevelMaybeFromInput,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

use super::TypeOfVec;

impl<T: TypeSized> Type for TypeOfVec<T> {
    type NonGeneric = TypeOfVec<T::NonGeneric>;
    type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<ValueOfVec<T::ValueMaybeFromInput>>;
    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        let ty_item = self.0.type_to_program(ctx);
        quote!(Vec<#ty_item>)
    }
    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a crate::program::ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric> {
        let ty_item = self.0.get_concrete_type_in(cts).into_owned();
        std::borrow::Cow::Owned(TypeOfVec(ty_item))
    }
    impl_type_for_sized! {}
}
impl<T: TypeSized> TypeSized for TypeOfVec<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T: TypeNonGenericSized> TypeNonGeneric for TypeOfVec<T> {
    type ValueNotFromInput = ValueOfVec<T::ValueNotFromInput>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        let ty_item = self.0.type_non_generic_to_into_tokens();
        quote!(Vec<#ty_item>)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}
impl<T: TypeNonGenericSized> TypeNonGenericSized for TypeOfVec<T> {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

impl<TT: TypeSized> TypeNonGenericIntoType<TypeOfVec<TT>> for TypeOfVec<TT::NonGeneric> {
    fn type_non_generic_into_type(self) -> TypeOfVec<TT> {
        TypeOfVec(self.0.type_non_generic_into_type())
    }
}

#[derive(Debug, Clone, ::mutatis::Mutate)]
pub(crate) struct ValueOfVec<V: ValueSized> {
    ty_item: <V as Value>::Type,
    values: Vec<V>,
}

impl<V: ValueSized> Arbitrary<'_> for ValueOfVec<V> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        ValueOfArrayTopLevelNotFromInput::<V>::arbitrary(u).map(From::from)
    }
    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        ValueOfArrayTopLevelNotFromInput::<V>::size_hint(depth)
    }
}

impl<V: ValueSized> From<ValueOfArrayTopLevelNotFromInput<V>> for ValueOfVec<V> {
    fn from(val_array: ValueOfArrayTopLevelNotFromInput<V>) -> Self {
        let (ty_item, values) = val_array.unwrap_inner();
        Self { ty_item, values }
    }
}

impl<V: ValueSized> Value for ValueOfVec<V> {
    type Type = TypeOfVec<V::Type>;

    fn ty(&self) -> Self::Type {
        TypeOfVec(self.ty_item.clone())
    }

    fn arbitrary_value_of_type(
        TypeOfVec(ty_item): &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(Self {
            ty_item: ty_item.clone(),
            values: std::iter::from_fn(|| {
                if u.arbitrary::<bool>().unwrap_or(false) {
                    Some(V::arbitrary_value_of_type(ty_item, u))
                } else {
                    None
                }
            })
            .collect::<arbitrary::Result<Vec<_>>>()?,
        })
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        if self.values.is_empty() {
            quote!(Vec::<::serde_json::Value>::new()).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = V::value_to_serde_json_value(v, ctx);
                quote!(#v ,)
            }))
            .into_token_stream2();
            quote!(vec![#values]).into_token_stream2()
        }
    }

    fn value_to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let vec = self.value_to_serde(ctx);
        quote!( ::serde_json::Value::Array(#vec) )
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for ValueOfVec<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.to_code(ctx, V::value_to_program)
    }
}

impl<V: ValueSized> ValueOfVec<V> {
    fn to_code<'a, TS: IntoTokens>(
        &'a self,
        ctx: &mut ProgramContext,
        mut map_val: impl FnMut(&'a V, &mut ProgramContext) -> TS,
    ) -> proc_macro2::TokenStream {
        if self.values.is_empty() {
            let ty_item = self.ty_item.type_to_program(ctx);
            quote!(Vec::<#ty_item>::new()).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = map_val(v, ctx);
                quote!(#v ,)
            }))
            .into_token_stream2();
            quote!(vec![#values]).into_token_stream2()
        }
    }
}

impl<V: ValueNotFromInputSized> ValueNotFromInput for ValueOfVec<V> {
    type TypeNonGeneric = TypeOfVec<V::TypeNonGeneric>;
    fn is_unreachable(&self) -> bool {
        self.values.iter().any(V::is_unreachable)
    }

    impl_pointer_value_not_from_input_to_into_tokens! {}
}
impl<V: ValueNotFromInputSized> ValueNotFromInputSized for ValueOfVec<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        if self.values.is_empty() {
            let ty_item = self.ty_item.type_non_generic_to_into_tokens();
            quote!(Vec::<#ty_item>::new()).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = v.value_not_from_input_to_into_tokens();
                quote!(#v ,)
            }));
            quote!(vec![#values]).into_token_stream2()
        }
    }
}
