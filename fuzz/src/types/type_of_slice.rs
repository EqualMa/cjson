use arbitrary::Arbitrary;
use mutatis::Generate;
use typed_quote::{IntoTokens, quote};

use crate::{
    program::ProgramContext,
    types::{
        Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized,
        TypeOfVec, TypeSized,
        array::{ArrayLen, ValueOfArrayToProgram, ValueOfArrayTopLevelNotFromInput},
    },
    utils::my_cow::MyCow,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, ValueTopLevelMaybeFromInput,
    },
};

use super::{TypeOfArray, TypeOfSlice};

mod mutate;

pub(crate) struct TypeOfSliceToProgram<T>(T);

impl<T: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>> TypeInProgram
    for TypeOfSliceToProgram<T>
{
    type TypeNonGeneric = TypeOfSlice<T::TypeNonGeneric>;
    fn to_ty(&self) -> impl IntoTokens {
        let ty_item = self.0.to_ty();
        quote!([#ty_item])
    }
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<super::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        self.0.generate_sample_inputs(g).map(|v| v.cast())
    }
}

impl<T: TypeSized> Type for TypeOfSlice<T> {
    type NonGeneric = TypeOfSlice<T::NonGeneric>;
    type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<ValueOfSlice<T::ValueMaybeFromInput>>;

    type TypeToProgram<'a>
        = TypeOfSliceToProgram<T::TypeToProgram<'a>>
    where
        Self: 'a;
    fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
        TypeOfSliceToProgram(self.0.type_to_program(ctx))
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
impl<T: TypeNonGenericSized> TypeNonGeneric for TypeOfSlice<T> {
    type ValueNotFromInput = ValueOfSlice<T::ValueNotFromInput>;

    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        TypeOfSliceToProgram(self.0.type_non_generic_to_program())
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl<TT: TypeSized> TypeNonGenericIntoType<TypeOfSlice<TT>> for TypeOfSlice<TT::NonGeneric> {
    fn type_non_generic_into_type(self) -> TypeOfSlice<TT> {
        TypeOfSlice(self.0.type_non_generic_into_type())
    }
}

#[derive(Debug, Clone, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct ValueOfSlice<V: ValueSized> {
    ty_item: V::Type,
    values: Vec<V>,
}
impl<V: ValueSized> ValueOfSlice<V> {
    pub(crate) fn unwrap_inner(self) -> (<V as Value>::Type, Vec<V>) {
        (self.ty_item, self.values)
    }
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

pub(crate) struct ValueOfSliceToProgram<'a, T, V>(ValueOfArrayToProgram<'a, T, V>);

impl<
    T: TypeInProgram<TypeNonGeneric = TNG>,
    V: ValueInProgramSized<TypeNonGeneric = TNG>,
    TNG: TypeNonGenericSized,
> ValueInProgram for ValueOfSliceToProgram<'_, T, V>
{
    fn ty(&self) -> impl IntoTokens {
        let ty_item = self.0.ty_item.to_ty();
        quote!([#ty_item])
    }
    fn to_expr_of_ref(&self) -> impl IntoTokens {
        let ref_arr = self.0.to_expr_of_ref();
        quote!( #ref_arr as &[_] )
    }

    fn to_expr_of_box(&self) -> impl IntoTokens {
        let box_arr = self.0.to_expr_of_box();
        quote!(#box_arr as Box<[_]>)
    }

    fn to_expr_of_rc(&self) -> impl IntoTokens {
        let rc_arr = self.0.to_expr_of_rc();
        quote!(#rc_arr as ::std::rc::Rc<[_]>)
    }

    fn to_expr_of_arc(&self) -> impl IntoTokens {
        let arc_arr = self.0.to_expr_of_arc();
        quote!(#arc_arr as ::std::sync::Arc<[_]>)
    }

    fn to_serde_expr(&self) -> impl IntoTokens {
        self.0.to_serde_expr()
    }

    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        self.0.to_serde_json_value_expr()
    }

    type TypeNonGeneric = TypeOfSlice<V::TypeNonGeneric>;
    fn generate_sample_inputs(
        &self,
        TypeOfSlice(ty_item): &Self::TypeNonGeneric,
        g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        self.0.impl_generate_sample_inputs(ty_item, g)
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

    fn generate_value_of_type(
        TypeOfSlice(ty_item): &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        let values = Self::generate_values(ty_item, limit.clone(), cx)?;

        Ok(Self {
            ty_item: ty_item.clone(),
            values,
        })
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        self.impl_mutate_without_mutating_type(limit, mutations)
    }

    fn value_to_program<'a, 'b>(
        &'a self,
        TypeOfSliceToProgram(ty_item): &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V> + ValueInProgram<TypeNonGeneric = TypeOfSlice<<V::Type as Type>::NonGeneric>>
    {
        ValueOfSliceToProgram(ValueOfArrayToProgram {
            ty_item: MyCow::Borrowed(ty_item),
            values: self
                .values
                .iter()
                .map(|v| v.value_sized_to_program(ty_item, ctx.as_mut()))
                .collect(),
        })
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

    fn value_not_from_input_to_program(
        &self,
    ) -> impl ValueInProgram<TypeNonGeneric = Self::TypeNonGeneric> {
        ValueOfSliceToProgram(ValueOfArrayToProgram {
            ty_item: MyCow::Owned(self.ty_item.type_non_generic_to_program()),
            values: self
                .values
                .iter()
                .map(|v| v.value_not_from_input_sized_to_program())
                .collect(),
        })
    }
}

impl<V: ValueSized> ValueOfSlice<V> {
    pub(crate) fn generate_values(
        ty_item: &V::Type,
        limit: crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Vec<V>> {
        let len = if limit.limited() {
            ArrayLen::new(0).unwrap()
        } else {
            <ArrayLen as ::mutatis::DefaultMutate>::DefaultMutate::default().generate(cx)?
        };

        let values =
            ValueOfArrayTopLevelNotFromInput::<V>::generate_values(ty_item, len, limit, cx)?;

        Ok(values)
    }
}
