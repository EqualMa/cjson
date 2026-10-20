use arbitrary::Arbitrary;
use proc_macro2::Literal;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::ProgramContext,
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized},
    value_from_input::ValueFromInput,
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

use super::{TypeOfArray, type_of_slice::ValueOfSlice};

impl<T: TypeSized> Type for TypeOfArray<T> {
    type NonGeneric = TypeOfArray<T::NonGeneric>;
    type ValueMaybeFromInput = ValueOfArray<T::ValueMaybeFromInput>;
    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.type_to_program(ctx);

        let array_len = Literal::usize_unsuffixed(array_len.0);
        quote!([#ty_item; #array_len])
    }
    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a crate::program::ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric> {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.get_concrete_type_in(cts).into_owned();
        std::borrow::Cow::Owned(TypeOfArray(ty_item, *array_len))
    }
    impl_type_for_sized! {}
}

impl<T: TypeSized> TypeSized for TypeOfArray<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T: TypeNonGenericSized> TypeNonGeneric for TypeOfArray<T> {
    type ValueNotFromInput = ValueOfArrayTopLevelNotFromInput<T::ValueNotFromInput>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.type_non_generic_to_into_tokens();

        let array_len = Literal::usize_unsuffixed(array_len.0);
        quote!([#ty_item; #array_len])
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl<TT: TypeSized> TypeNonGenericIntoType<TypeOfArray<TT>> for TypeOfArray<TT::NonGeneric> {
    fn type_non_generic_into_type(self) -> TypeOfArray<TT> {
        TypeOfArray(self.0.type_non_generic_into_type(), self.1)
    }
}

impl<T: TypeNonGenericSized> TypeNonGenericSized for TypeOfArray<T> {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[mutatis(default_mutate = false)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) enum ValueOfArray<V: ValueSized> {
    AllFromInput(ValueFromInput<TypeOfArray<<V as Value>::Type>>),
    NotAllFromInput(ValueOfArrayTopLevelNotFromInput<V>),
}

impl<V: ValueSized> ::mutatis::DefaultMutate for ValueOfArray<V> {
    type DefaultMutate = ValueOfArrayMutator<
        V,
        <ValueFromInput<TypeOfArray<<V as Value>::Type>> as ::mutatis::DefaultMutate>::DefaultMutate,
        <ValueOfArrayTopLevelNotFromInput<V> as ::mutatis::DefaultMutate>::DefaultMutate,
    >;
}

#[derive(Debug, Clone, ::mutatis::Mutate)]
#[mutatis(default_mutate = false)]
pub(crate) struct ValueOfArrayTopLevelNotFromInput<V: Value> {
    ty_item: <V as Value>::Type,
    values: Vec<V>,
}

impl<V: Value> ::mutatis::DefaultMutate for ValueOfArrayTopLevelNotFromInput<V> {
    type DefaultMutate = ValueOfArrayTopLevelNotFromInputMutator<
        V,
        <<V as Value>::Type as ::mutatis::DefaultMutate>::DefaultMutate,
        <Vec<V> as ::mutatis::DefaultMutate>::DefaultMutate,
    >;
}

impl<V: Value> ValueOfArrayTopLevelNotFromInput<V> {
    pub(crate) fn unwrap_inner(self) -> (<V as Value>::Type, Vec<V>) {
        (self.ty_item, self.values)
    }
}

impl<V: ValueSized> From<ValueOfSlice<V>> for ValueOfArrayTopLevelNotFromInput<V> {
    fn from(value: ValueOfSlice<V>) -> Self {
        let (ty_item, values) = value.unwrap_inner();
        Self { ty_item, values }
    }
}

impl<V: Value> Arbitrary<'_> for ValueOfArrayTopLevelNotFromInput<V> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        let ty_item = u.arbitrary::<V::Type>()?;
        let values = std::iter::from_fn(|| {
            if bool::arbitrary(u).unwrap_or(false) {
                Some(V::arbitrary_value_of_type(&ty_item, u))
            } else {
                None
            }
        })
        .collect::<arbitrary::Result<Vec<_>>>()?;

        Ok(Self { ty_item, values })
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        (
            <V::Type>::size_hint(depth).0 + bool::size_hint(depth).0,
            None,
        )
    }
}

impl<V: ValueSized> Value for ValueOfArray<V> {
    type Type = TypeOfArray<V::Type>;

    fn ty(&self) -> Self::Type {
        match self {
            ValueOfArray::AllFromInput(val) => val.ty(),
            ValueOfArray::NotAllFromInput(val) => val.ty(),
        }
    }

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        if u.arbitrary::<bool>()? {
            Ok(Self::AllFromInput(ValueFromInput::new(ty.clone())))
        } else {
            Ok(Self::NotAllFromInput(
                ValueOfArrayTopLevelNotFromInput::arbitrary_value_of_type(ty, u)?,
            ))
        }
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueOfArray::AllFromInput(this) => this.value_to_serde(ctx).into_token_stream2(),
            ValueOfArray::NotAllFromInput(this) => this.value_to_serde(ctx).into_token_stream2(),
        }
    }

    fn value_to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueOfArray::AllFromInput(this) => {
                this.value_to_serde_json_value(ctx).into_token_stream2()
            }
            ValueOfArray::NotAllFromInput(this) => {
                this.value_to_serde_json_value(ctx).into_token_stream2()
            }
        }
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for ValueOfArray<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueOfArray::AllFromInput(this) => this.value_to_program(ctx).into_token_stream2(),
            ValueOfArray::NotAllFromInput(this) => this.value_to_program(ctx).into_token_stream2(),
        }
    }
}

impl<V: ValueSized> Value for ValueOfArrayTopLevelNotFromInput<V> {
    type Type = TypeOfArray<V::Type>;

    fn ty(&self) -> Self::Type {
        TypeOfArray(self.ty_item.clone(), ArrayLen(self.values.len()))
    }

    fn arbitrary_value_of_type(
        TypeOfArray(ty_item, ArrayLen(array_len)): &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(ValueOfArrayTopLevelNotFromInput {
            ty_item: ty_item.clone(),
            values: {
                let mut values = vec![];
                while values.len() < *array_len {
                    values.push(V::arbitrary_value_of_type(ty_item, u)?);
                }
                values
            },
        })
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        if self.values.is_empty() {
            quote!([] as [::serde_json::Value; 0]).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = V::value_to_serde_json_value(v, ctx);
                quote!( #v , )
            }));
            quote!([#values]).into_token_stream2()
        }
    }

    fn value_to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let arr = self.value_to_serde(ctx);
        quote!( ::serde_json::Value::Array(From::from(#arr)) )
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for ValueOfArrayTopLevelNotFromInput<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.to_code(ctx, V::value_to_program)
    }
}

impl<V: Value> ValueOfArrayTopLevelNotFromInput<V> {
    fn to_code<'a, TS: IntoTokens>(
        &'a self,
        ctx: &mut ProgramContext,
        mut map_val: impl FnMut(&'a V, &mut ProgramContext) -> TS,
    ) -> proc_macro2::TokenStream {
        if self.values.is_empty() {
            let ty = self.ty_item.type_to_program(ctx);
            quote!([] as [#ty; 0]).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = map_val(v, ctx);
                quote!( #v , )
            }));
            quote!([#values]).into_token_stream2()
        }
    }
}

impl<V: ValueNotFromInputSized> ValueNotFromInput for ValueOfArrayTopLevelNotFromInput<V> {
    type TypeNonGeneric = TypeOfArray<V::TypeNonGeneric>;
    fn is_unreachable(&self) -> bool {
        self.values.iter().any(V::is_unreachable)
    }
    impl_pointer_value_not_from_input_to_into_tokens! {}
}

impl<V: ValueNotFromInputSized> ValueNotFromInputSized for ValueOfArrayTopLevelNotFromInput<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;

    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        if self.values.is_empty() {
            let ty = self.ty_item.type_non_generic_to_into_tokens();
            quote!([] as [#ty; 0]).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = v.value_not_from_input_to_into_tokens();
                quote!(#v ,)
            }));

            quote!([#values]).into_token_stream2()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ArrayLen(usize);

impl ArrayLen {
    // serde supports array of length up to 32
    const RANGE: std::ops::RangeInclusive<u8> = 0..=32;
}

impl Arbitrary<'_> for ArrayLen {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        u.int_in_range::<u8>(Self::RANGE).map(|v| Self(v.into()))
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        u8::size_hint(depth)
    }
}

mod mutate_array_len;
