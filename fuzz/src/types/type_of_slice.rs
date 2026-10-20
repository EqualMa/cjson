use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeOfVec, TypeSized,
        impl_type_of_array::{ArrayLen, ValueOfArrayTopLevelNotFromInput},
    },
    values::{Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

use super::{TypeOfArray, TypeOfSlice};

impl<T: TypeSized> Type for TypeOfSlice<T> {
    type NonGeneric = TypeOfSlice<T::NonGeneric>;
    type ValueMaybeFromInput = ValueOfSlice<T::ValueMaybeFromInput>;
    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        let ty_item = self.0.type_to_program(ctx);
        quote!([#ty_item])
    }
    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a crate::program::ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric> {
        let ty_item = self.0.get_concrete_type_in(cts);
        std::borrow::Cow::Owned(TypeOfSlice(ty_item.into_owned()))
    }

    type TopLevelInputType = TypeOfVec<T>;

    fn type_from_top_level_input(TypeOfVec(ty_item): &Self::TopLevelInputType) -> Self {
        TypeOfSlice(ty_item.clone())
    }

    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
        let TypeOfSlice(ty_item) = self;
        TypeOfVec(ty_item.clone())
    }
}
impl<T: TypeSized> TypeSized for TypeOfSlice<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}
impl<T: TypeNonGenericSized> TypeNonGeneric for TypeOfSlice<T> {
    type ValueNotFromInput = ValueOfSlice<T::ValueNotFromInput>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        let ty_item = self.0.type_non_generic_to_into_tokens();
        quote!([#ty_item])
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}
impl<T: TypeNonGenericSized> TypeNonGenericSized for TypeOfSlice<T> {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

impl<TT: TypeSized> TypeNonGenericIntoType<TypeOfSlice<TT>> for TypeOfSlice<TT::NonGeneric> {
    fn type_non_generic_into_type(self) -> TypeOfSlice<TT> {
        TypeOfSlice(self.0.type_non_generic_into_type())
    }
}

#[derive(Debug, Clone, ::mutatis::Mutate)]
#[mutatis(default_mutate = false)]
pub(crate) struct ValueOfSlice<V: ValueSized> {
    ty_item: V::Type,
    values: Vec<V>,
}
impl<V: ValueSized> ValueOfSlice<V> {
    pub(crate) fn unwrap_inner(self) -> (<V as Value>::Type, Vec<V>) {
        (self.ty_item, self.values)
    }
}

impl<V: ValueSized> ::mutatis::DefaultMutate for ValueOfSlice<V> {
    type DefaultMutate = ValueOfSliceMutator<
        V,
        <V::Type as ::mutatis::DefaultMutate>::DefaultMutate,
        <Vec<V> as ::mutatis::DefaultMutate>::DefaultMutate,
    >;
}

impl<V: ValueSized> Arbitrary<'_> for ValueOfSlice<V> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        ValueOfArrayTopLevelNotFromInput::<V>::arbitrary(u).map(From::from)
    }
    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        ValueOfArrayTopLevelNotFromInput::<V>::size_hint(depth)
    }
}

impl<V: ValueSized> From<ValueOfArrayTopLevelNotFromInput<V>> for ValueOfSlice<V> {
    fn from(val_array: ValueOfArrayTopLevelNotFromInput<V>) -> Self {
        let (ty_item, values) = val_array.unwrap_inner();
        Self { ty_item, values }
    }
}

impl<V: ValueSized> Value for ValueOfSlice<V> {
    type Type = TypeOfSlice<V::Type>;
    fn ty(&self) -> Self::Type {
        TypeOfSlice(self.ty_item.clone())
    }

    fn arbitrary_value_of_type(
        TypeOfSlice(ty_item): &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        let ty_array = TypeOfArray(ty_item.clone(), ArrayLen::arbitrary(u)?);

        let val_array =
            ValueOfArrayTopLevelNotFromInput::<V>::arbitrary_value_of_type(&ty_array, u)?;

        Ok(val_array.into())
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.val_array().value_to_serde(ctx).into_token_stream2()
    }

    fn value_to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.val_array()
            .value_to_serde_json_value(ctx)
            .into_token_stream2()
    }

    fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let arr = self.val_array().value_to_program(ctx).into_token_stream2();
        quote!( &(#arr) as &[_] )
    }

    fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let box_arr = self
            .val_array()
            .box_value_to_program(ctx)
            .into_token_stream2();
        quote!(#box_arr as Box<[_]>)
    }

    fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let rc_arr = self
            .val_array()
            .rc_value_to_program(ctx)
            .into_token_stream2();
        quote!(#rc_arr as ::std::rc::Rc<[_]>)
    }

    fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let arc_arr = self
            .val_array()
            .arc_value_to_program(ctx)
            .into_token_stream2();
        quote!(#arc_arr as ::std::sync::Arc<[_]>)
    }
}

impl<V: ValueSized> ValueSized for ValueOfSlice<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        crate::values::cannot_initiate("value of slice <[_]> in value_to_program")
    }
}

impl<V: ValueSized> ValueOfSlice<V> {
    fn val_array(&self) -> ValueOfArrayTopLevelNotFromInput<V> {
        ValueOfArrayTopLevelNotFromInput::<V>::from(self.clone())
    }
}

impl<V: ValueNotFromInputSized> ValueNotFromInput for ValueOfSlice<V> {
    type TypeNonGeneric = TypeOfSlice<V::TypeNonGeneric>;

    fn is_unreachable(&self) -> bool {
        self.values.iter().any(V::is_unreachable)
    }

    fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let arr = self
            .val_array()
            .value_not_from_input_to_into_tokens()
            .into_token_stream2();
        quote!( &(#arr) as &[_] )
    }

    fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let box_arr = self
            .val_array()
            .box_value_not_from_input_to_into_tokens()
            .into_token_stream2();
        quote!(#box_arr as Box<[_]>)
    }

    fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let rc_arr = self
            .val_array()
            .rc_value_not_from_input_to_into_tokens()
            .into_token_stream2();
        quote!(#rc_arr as ::std::rc::Rc<[_]>)
    }

    fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let arc_arr = self
            .val_array()
            .arc_value_not_from_input_to_into_tokens()
            .into_token_stream2();
        quote!(#arc_arr as ::std::sync::Arc<[_]>)
    }
}

impl<V: ValueNotFromInputSized> ValueNotFromInputSized for ValueOfSlice<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        crate::values::cannot_initiate(
            "value of slice <[_]> in value_not_from_input_to_into_tokens",
        )
    }
}
