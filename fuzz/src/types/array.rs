use arbitrary::Arbitrary;
use proc_macro2::Literal;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::ProgramContext,
    types::{
        GeneratedGenericType, Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType,
        TypeNonGenericSized, TypeSized,
    },
    utils::my_cow::MyCow,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, ValueTopLevelMaybeFromInput, impl_pointer_value_not_from_input_to_into_tokens,
        impl_pointer_value_to_program,
    },
};

use super::{TypeOfArray, type_of_slice::ValueOfSlice};

pub(crate) struct TypeOfArrayToProgram<T>(T, ArrayLen);

impl<T: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>> TypeInProgram
    for TypeOfArrayToProgram<T>
{
    type TypeNonGeneric = TypeOfArray<T::TypeNonGeneric>;
    fn to_ty(&self) -> impl IntoTokens {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.to_ty();

        let array_len = Literal::usize_unsuffixed(array_len.0);
        quote!([#ty_item; #array_len])
    }
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.generate_sample_inputs(g)?.into_owned();
        Ok(GeneratedGenericType::Owned(TypeOfArray(
            ty_item, *array_len,
        )))
    }
}

impl<T: TypeSized> Type for TypeOfArray<T> {
    type NonGeneric = TypeOfArray<T::NonGeneric>;
    type ValueMaybeFromInput = ValueOfArray<T::ValueMaybeFromInput>;
    type TypeToProgram<'a>
        = TypeOfArrayToProgram<T::TypeToProgram<'a>>
    where
        Self: 'a;
    fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.type_to_program(ctx);

        TypeOfArrayToProgram(ty_item, *array_len)
    }
    impl_type_for_sized! {}
}

impl<T: TypeSized> TypeSized for TypeOfArray<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T: TypeNonGenericSized> TypeNonGeneric for TypeOfArray<T> {
    type ValueNotFromInput = ValueOfArrayTopLevelNotFromInput<T::ValueNotFromInput>;
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        let Self(ty_item, array_len) = self;
        let ty_item = ty_item.type_non_generic_to_program();

        TypeOfArrayToProgram(ty_item, *array_len)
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

pub(crate) type ValueOfArray<V> = ValueTopLevelMaybeFromInput<ValueOfArrayTopLevelNotFromInput<V>>;

#[derive(Debug, Clone, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct ValueOfArrayTopLevelNotFromInput<V: Value> {
    ty_item: <V as Value>::Type,
    values: Vec<V>,
}

mod mutate_array;
mod mutate_array_len;
mod mutate_value;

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

pub(crate) struct ValueOfArrayToProgram<'a, T, V> {
    pub(crate) ty_item: MyCow<'a, T>,
    pub(crate) values: Vec<V>,
}

impl<
    T: TypeInProgram<TypeNonGeneric = TNG>,
    V: ValueInProgramSized<TypeNonGeneric = TNG>,
    TNG: TypeNonGenericSized,
> ValueInProgram for ValueOfArrayToProgram<'_, T, V>
{
    fn ty(&self) -> impl IntoTokens {
        let ty_item = self.ty_item.to_ty();

        let array_len = Literal::usize_unsuffixed(self.values.len());
        quote!([#ty_item; #array_len])
    }

    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        if self.values.is_empty() {
            quote!([] as [::serde_json::Value; 0]).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = v.to_serde_json_value_expr();
                quote!( #v , )
            }));
            quote!([#values]).into_token_stream2()
        }
    }

    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        let arr = self.to_serde_expr();
        quote!( ::serde_json::Value::Array(From::from(#arr)) )
    }

    type TypeNonGeneric = TypeOfArray<T::TypeNonGeneric>;
    fn generate_sample_inputs(
        &self,
        TypeOfArray(ty_item, _array_len): &Self::TypeNonGeneric,
        g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        self.impl_generate_sample_inputs(ty_item, g)
    }
}

impl<
    T: TypeInProgram<TypeNonGeneric = TNG>,
    V: ValueInProgramSized<TypeNonGeneric = TNG>,
    TNG: TypeNonGenericSized,
> ValueOfArrayToProgram<'_, T, V>
{
    pub(crate) fn impl_generate_sample_inputs(
        &self,
        ty_item: &TNG,
        mut g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        for v in &self.values {
            v.generate_sample_inputs(ty_item, g.as_mut())?;
        }
        Ok(())
    }
}

impl<
    T: TypeInProgram<TypeNonGeneric = TNG>,
    V: ValueInProgramSized<TypeNonGeneric = TNG>,
    TNG: TypeNonGenericSized,
> ValueInProgramSized for ValueOfArrayToProgram<'_, T, V>
{
    fn to_expr(&self) -> impl IntoTokens {
        if self.values.is_empty() {
            let ty = self.ty_item.to_ty();
            quote!([] as [#ty; 0]).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = v.to_expr();
                quote!( #v , )
            }));
            quote!([#values]).into_token_stream2()
        }
    }
}

impl<V: ValueSized> ValueOfArrayTopLevelNotFromInput<V> {
    pub(crate) fn generate_values(
        ty_item: &V::Type,
        ArrayLen(array_len): ArrayLen,
        mut limit: crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Vec<V>> {
        _ = limit.acquire();
        let mut values = vec![];
        while values.len() < array_len {
            let ref mut limit = limit.clone();
            values.push(V::generate_value_of_type(ty_item, limit, cx)?);
        }
        Ok(values)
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

    fn generate_value_of_type(
        TypeOfArray(ty_item, array_len): &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Ok(ValueOfArrayTopLevelNotFromInput {
            ty_item: ty_item.clone(),
            values: Self::generate_values(ty_item, *array_len, limit.clone(), cx)?,
        })
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        let mut limit = limit.clone();
        _ = limit.acquire();
        for value in &mut self.values {
            let ref mut limit = limit.clone();
            () = value.mutate_without_mutating_type(limit, mutations)?;
        }

        Ok(())
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for ValueOfArrayTopLevelNotFromInput<V> {
    type TypeSized = Self::Type;

    fn value_sized_to_program<'a, 'b>(
        &'a self,
        TypeOfArrayToProgram(ty_item, array_len): &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V>
    + ValueInProgramSized<TypeNonGeneric = TypeOfArray<<V::Type as Type>::NonGeneric>> {
        assert_eq!(array_len.0, self.values.len());
        ValueOfArrayToProgram {
            values: self
                .values
                .iter()
                .map(|v| v.value_sized_to_program(&ty_item, ctx.as_mut()))
                .collect(),
            ty_item: MyCow::Borrowed(ty_item),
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
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
        ValueOfArrayToProgram {
            ty_item: MyCow::Owned(self.ty_item.type_non_generic_to_program()),
            values: self
                .values
                .iter()
                .map(|v| v.value_not_from_input_sized_to_program())
                .collect(),
        }
    }
}

// TODO: deserialize with validation
#[derive(Debug, Clone, Copy, PartialEq, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct ArrayLen(usize);

impl ArrayLen {
    // serde supports array of length up to 32
    const RANGE: std::ops::RangeInclusive<u8> = 0..=32;

    pub(crate) fn new(v: usize) -> Option<Self> {
        let v_u8: u8 = v.try_into().ok()?;
        Self::RANGE.contains(&v_u8).then(|| Self(v))
    }
}

impl Arbitrary<'_> for ArrayLen {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        u.int_in_range::<u8>(Self::RANGE).map(|v| Self(v.into()))
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        u8::size_hint(depth)
    }
}

#[cfg(test)]
mod tests;
