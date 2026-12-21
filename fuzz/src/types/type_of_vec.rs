use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::ProgramContext,
    types::{
        Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized,
        TypeSized, array::ValueOfArrayTopLevelNotFromInput,
    },
    utils::my_cow::MyCow,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, ValueTopLevelMaybeFromInput, impl_pointer_value_not_from_input_to_into_tokens,
        impl_pointer_value_to_program,
    },
};

use super::TypeOfVec;

pub(crate) struct TypeOfVecToProgram<T>(T);

impl<T: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>> TypeInProgram
    for TypeOfVecToProgram<T>
{
    type TypeNonGeneric = TypeOfVec<T::TypeNonGeneric>;
    fn to_ty(&self) -> impl IntoTokens {
        let ty_item = self.0.to_ty();
        quote!( Vec<#ty_item> )
    }
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<super::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        self.0.generate_sample_inputs(g).map(|v| v.cast())
    }
}

impl<T: TypeSized> Type for TypeOfVec<T> {
    type NonGeneric = TypeOfVec<T::NonGeneric>;
    type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<ValueOfVec<T::ValueMaybeFromInput>>;
    type TypeToProgram<'a>
        = TypeOfVecToProgram<T::TypeToProgram<'a>>
    where
        Self: 'a;
    fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
        let ty_item = self.0.type_to_program(ctx);
        TypeOfVecToProgram(ty_item)
    }
    impl_type_for_sized! {}
}
impl<T: TypeSized> TypeSized for TypeOfVec<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T: TypeNonGenericSized> TypeNonGeneric for TypeOfVec<T> {
    type ValueNotFromInput = ValueOfVec<T::ValueNotFromInput>;

    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        let ty_item = self.0.type_non_generic_to_program();
        TypeOfVecToProgram(ty_item)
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

#[derive(Debug, Clone, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct ValueOfVec<V: ValueSized> {
    pub(crate) ty_item: <V as Value>::Type,
    pub(crate) values: Vec<V>,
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

pub(crate) struct ValueOfVecToProgram<T, V> {
    ty_item: T,
    values: Vec<V>,
}

impl<T: TypeInProgram, V: ValueInProgramSized> ValueInProgram for ValueOfVecToProgram<T, V> {
    fn ty(&self) -> impl IntoTokens {
        let ty_item = self.ty_item.to_ty();
        quote!( Vec<#ty_item> )
    }
    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        if self.values.is_empty() {
            quote!(Vec::<::serde_json::Value>::new()).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = V::to_serde_json_value_expr(v);
                quote!(#v ,)
            }));
            quote!(vec![#values]).into_token_stream2()
        }
    }

    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        let vec = self.to_serde_expr();
        quote!( ::serde_json::Value::Array(#vec) )
    }

    type TypeNonGeneric = TypeOfVec<V::TypeNonGeneric>;

    fn generate_sample_inputs(
        &self,
        TypeOfVec(ty): &Self::TypeNonGeneric,
        mut g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        for v in &self.values {
            () = v.generate_sample_inputs(ty, g.as_mut())?;
        }
        Ok(())
    }
}

impl<T: TypeInProgram, V: ValueInProgramSized> ValueInProgramSized for ValueOfVecToProgram<T, V> {
    fn to_expr(&self) -> impl IntoTokens {
        if self.values.is_empty() {
            let ty_item = self.ty_item.to_ty();
            quote!( Vec::<#ty_item>::new() ).into_token_stream2()
        } else {
            let values = IterTokens(self.values.iter().map(|v| {
                let v = v.to_expr();
                quote!(#v ,)
            }));
            quote!(vec![#values]).into_token_stream2()
        }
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

    fn generate_value_of_type(
        TypeOfVec(ty_item): &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Ok(Self {
            ty_item: ty_item.clone(),
            values: Self::generate_values(ty_item, limit.clone(), cx)?,
        })
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        self.impl_mutate_without_mutating_type(limit, mutations)
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for ValueOfVec<V> {
    type TypeSized = Self::Type;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        TypeOfVecToProgram(ty_item): &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V>
    + ValueInProgramSized<TypeNonGeneric = TypeOfVec<<V::Type as Type>::NonGeneric>> {
        ValueOfVecToProgram {
            ty_item: MyCow::Borrowed(ty_item),
            values: self
                .values
                .iter()
                .map(|v| v.value_sized_to_program(ty_item, ctx.as_mut()))
                .collect(),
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
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
        ValueOfVecToProgram {
            ty_item: self.ty_item.type_non_generic_to_program(),
            values: self
                .values
                .iter()
                .map(|v| v.value_not_from_input_sized_to_program())
                .collect(),
        }
    }
}

impl<V: ValueSized> ValueOfVec<V> {
    pub(crate) fn generate_values(
        ty_item: &V::Type,
        mut limit: crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Vec<V>> {
        if limit.acquire().is_err() {
            return Ok(Vec::new());
        }

        std::iter::from_fn(|| {
            if cx.rng().gen_bool() {
                let ref mut limit = limit.clone();
                Some(V::generate_value_of_type(ty_item, limit, cx))
            } else {
                None
            }
        })
        .collect::<mutatis::Result<Vec<_>>>()
    }
}
