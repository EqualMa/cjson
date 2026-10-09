use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::{ConcreteTypes, ProgramContext},
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized},
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized, ValueTopLevelMaybeFromInput,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

use super::{CJsonTuple, Tuple};

impl<'a, T: Arbitrary<'a>> Arbitrary<'a> for CJsonTuple<T> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let len = u.int_in_range::<u8>(1..=12)?;
        let len: usize = len.into();
        let els = std::iter::repeat_with(|| T::arbitrary(u))
            .take(len)
            .collect::<arbitrary::Result<Vec<T>>>()?;
        Ok(Self(els))
    }
    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        let (len, _) = u8::size_hint(depth);
        let (el_lower, el_upper) = T::size_hint(depth);
        (
            len + el_lower,
            if let Some(el_upper) = el_upper {
                Some(len + (el_upper * 12))
            } else {
                None
            },
        )
    }
}

impl<T: TypeSized> Type for CJsonTuple<T> {
    type NonGeneric = CJsonTuple<T::NonGeneric>;
    type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<CJsonTuple<T::ValueMaybeFromInput>>;
    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        let ts = IterTokens(self.0.iter().map(|ty| {
            let ty = ty.type_to_program(ctx);
            quote!(#ty ,)
        }))
        .into_token_stream2();
        quote!( (#ts) )
    }
    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric> {
        std::borrow::Cow::Owned(CJsonTuple(
            self.0
                .iter()
                .map(|t| t.get_concrete_type_in(cts).into_owned())
                .collect(),
        ))
    }
    impl_type_for_sized! {}
}
impl<T: TypeSized> TypeSized for CJsonTuple<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T: TypeNonGenericSized> TypeNonGeneric for CJsonTuple<T> {
    type ValueNotFromInput = CJsonTuple<T::ValueNotFromInput>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        let ts = IterTokens(self.0.iter().map(|ty| {
            let ty = ty.type_non_generic_to_into_tokens();
            quote!(#ty ,)
        }));
        quote!( (#ts) )
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl<TT: TypeSized> TypeNonGenericIntoType<CJsonTuple<TT>> for CJsonTuple<TT::NonGeneric> {
    fn type_non_generic_into_type(self) -> CJsonTuple<TT> {
        CJsonTuple(
            self.0
                .into_iter()
                .map(|t| t.type_non_generic_into_type())
                .collect(),
        )
    }
}

impl<T: TypeNonGenericSized> TypeNonGenericSized for CJsonTuple<T> {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

impl<V: ValueSized> Value for CJsonTuple<V> {
    type Type = CJsonTuple<V::Type>;

    fn ty(&self) -> Self::Type {
        CJsonTuple(self.0.iter().map(|v| v.ty()).collect())
    }

    fn arbitrary_value_of_type(
        CJsonTuple(ty_els): &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(CJsonTuple(
            ty_els
                .iter()
                .map(|ty| V::arbitrary_value_of_type(ty, u))
                .collect::<arbitrary::Result<Vec<V>>>()?,
        ))
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.to_code(ctx, V::value_to_serde)
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for CJsonTuple<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.to_code(ctx, V::value_to_program)
    }
}
impl<V: Value> CJsonTuple<V> {
    fn to_code<'a, TS: IntoTokens, F: FnMut(&'a V, &mut ProgramContext) -> TS>(
        &'a self,
        ctx: &mut ProgramContext,
        mut map_val: F,
    ) -> impl use<'a, V, TS, F> + IntoTokens {
        let ts = IterTokens(self.0.iter().map(|v| {
            let v = map_val(v, ctx);
            quote!(#v ,)
        }))
        .into_token_stream2();
        quote!( (#ts) )
    }
}

impl<V: ValueNotFromInputSized> ValueNotFromInput for CJsonTuple<V> {
    type TypeNonGeneric = CJsonTuple<V::TypeNonGeneric>;
    fn is_unreachable(&self) -> bool {
        self.0.iter().any(V::is_unreachable)
    }
    impl_pointer_value_not_from_input_to_into_tokens! {}
}
impl<V: ValueNotFromInputSized> ValueNotFromInputSized for CJsonTuple<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let ts = IterTokens(self.0.iter().map(|v| {
            let v = v.value_not_from_input_to_into_tokens();
            quote!(#v ,)
        }));
        quote!( (#ts) )
    }
}

impl<T1: TypeSized, T2: TypeSized> Type for Tuple<(T1, T2)> {
    type NonGeneric = Tuple<(T1::NonGeneric, T2::NonGeneric)>;
    type ValueMaybeFromInput =
        ValueTopLevelMaybeFromInput<Tuple<(T1::ValueMaybeFromInput, T2::ValueMaybeFromInput)>>;
    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T1, T2> + IntoTokens {
        let Self((t1, t2)) = self;
        let t1 = t1.type_to_program(ctx);
        let t2 = t2.type_to_program(ctx);
        quote!((#t1, #t2,))
    }
    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric> {
        let Self((t1, t2)) = self;
        std::borrow::Cow::Owned(Tuple((
            T1::get_concrete_type_in(t1, cts).into_owned(),
            T2::get_concrete_type_in(t2, cts).into_owned(),
        )))
    }
    impl_type_for_sized! {}
}

impl<T1: TypeSized, T2: TypeSized> TypeSized for Tuple<(T1, T2)> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T1: TypeNonGenericSized, T2: TypeNonGenericSized> TypeNonGeneric for Tuple<(T1, T2)> {
    type ValueNotFromInput = Tuple<(T1::ValueNotFromInput, T2::ValueNotFromInput)>;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        let Self((t1, t2)) = self;
        let t1 = t1.type_non_generic_to_into_tokens();
        let t2 = t2.type_non_generic_to_into_tokens();
        quote!((#t1, #t2,))
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl<T1: TypeNonGenericSized, T2: TypeNonGenericSized> TypeNonGenericSized for Tuple<(T1, T2)> {
    type ValueNotFromInputSized = Self::ValueNotFromInput;
}

impl<T1T: TypeSized, T2T: TypeSized> TypeNonGenericIntoType<Tuple<(T1T, T2T)>>
    for Tuple<(T1T::NonGeneric, T2T::NonGeneric)>
{
    fn type_non_generic_into_type(self) -> Tuple<(T1T, T2T)> {
        let Self((t1, t2)) = self;

        Tuple((
            t1.type_non_generic_into_type(),
            t2.type_non_generic_into_type(),
        ))
    }
}

impl<T1: ValueSized, T2: ValueSized> Value for Tuple<(T1, T2)> {
    type Type = Tuple<(T1::Type, T2::Type)>;

    fn ty(&self) -> Self::Type {
        let Self((t1, t2)) = self;
        Tuple((t1.ty(), t2.ty()))
    }

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        let Tuple((t1, t2)) = ty;

        Ok(Self((
            T1::arbitrary_value_of_type(t1, u)?,
            T2::arbitrary_value_of_type(t2, u)?,
        )))
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, T1, T2> + IntoTokens {
        let Self((t1, t2)) = self;
        let t1 = t1.value_to_serde(ctx);
        let t2 = t2.value_to_serde(ctx);
        quote!( (#t1, #t2,) )
    }

    impl_pointer_value_to_program! {'_, T1, T2}
}
impl<T1: ValueSized, T2: ValueSized> ValueSized for Tuple<(T1, T2)> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T1, T2> + IntoTokens {
        let Self((t1, t2)) = self;
        let t1 = t1.value_to_program(ctx);
        let t2 = t2.value_to_program(ctx);
        quote!( (#t1, #t2,) )
    }
}

impl<T1: ValueNotFromInputSized, T2: ValueNotFromInputSized> ValueNotFromInput for Tuple<(T1, T2)> {
    type TypeNonGeneric = Tuple<(T1::TypeNonGeneric, T2::TypeNonGeneric)>;
    fn is_unreachable(&self) -> bool {
        let Self((t1, t2)) = self;
        t1.is_unreachable() || t2.is_unreachable()
    }
    impl_pointer_value_not_from_input_to_into_tokens! {}
}
impl<T1: ValueNotFromInputSized, T2: ValueNotFromInputSized> ValueNotFromInputSized
    for Tuple<(T1, T2)>
{
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let Self((t1, t2)) = self;
        let t1 = t1.value_not_from_input_to_into_tokens();
        let t2 = t2.value_not_from_input_to_into_tokens();
        quote!( (#t1, #t2,) )
    }
}
