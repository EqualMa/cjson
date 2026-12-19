use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::ProgramContext,
    types::{
        Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized,
    },
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized, ValueTopLevelMaybeFromInput, impl_pointer_value_not_from_input_to_into_tokens,
        impl_pointer_value_to_program,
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

pub(crate) struct CJsonTupleTypeToProgram<T>(Vec<T>);

impl<T: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>> TypeInProgram
    for CJsonTupleTypeToProgram<T>
{
    type TypeNonGeneric = CJsonTuple<T::TypeNonGeneric>;
    fn to_ty(&self) -> impl IntoTokens {
        let ts = IterTokens(self.0.iter().map(|ty| {
            let ty = ty.to_ty();
            quote!(#ty ,)
        }));
        quote!( (#ts) )
    }
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        mut g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<super::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        let ty = self
            .0
            .iter()
            .map(|v| v.generate_sample_inputs(g.as_mut()).map(|v| v.into_owned()))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(CJsonTuple(ty).into())
    }
}

impl<T: TypeSized> Type for CJsonTuple<T> {
    type NonGeneric = CJsonTuple<T::NonGeneric>;
    type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<CJsonTuple<T::ValueMaybeFromInput>>;
    type TypeToProgram<'a>
        = CJsonTupleTypeToProgram<T::TypeToProgram<'a>>
    where
        Self: 'a;
    fn type_to_program(&self, mut ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
        CJsonTupleTypeToProgram(
            self.0
                .iter()
                .map(|t| t.type_to_program(ctx.as_mut()))
                .collect(),
        )
    }
    impl_type_for_sized! {}
}
impl<T: TypeSized> TypeSized for CJsonTuple<T> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T: TypeNonGenericSized> TypeNonGeneric for CJsonTuple<T> {
    type ValueNotFromInput = CJsonTuple<T::ValueNotFromInput>;
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        CJsonTupleTypeToProgram(
            self.0
                .iter()
                .map(|t| t.type_non_generic_to_program())
                .collect(),
        )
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

    fn generate_value_of_type(
        CJsonTuple(ty_els): &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Ok(CJsonTuple(
            ty_els
                .iter()
                .map(|ty| V::generate_value_of_type(ty, limit, cx))
                .collect::<mutatis::Result<Vec<V>>>()?,
        ))
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        self.0
            .iter_mut()
            .map(|v| V::mutate_without_mutating_type(v, limit, mutations))
            .collect()
    }

    impl_pointer_value_to_program! {'_, V}
}

pub(crate) struct CJsonTupleValueToProgram<T>(Vec<T>);

impl<T: ValueInProgramSized> ValueInProgram for CJsonTupleValueToProgram<T> {
    fn ty(&self) -> impl IntoTokens {
        let ts = IterTokens(self.0.iter().map(|val| {
            let ty = val.ty();
            quote!(#ty ,)
        }));
        quote!( (#ts) )
    }

    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        let ts = IterTokens(self.0.iter().map(|v| {
            let v = v.to_serde_expr();
            quote!(#v ,)
        }));
        quote!( (#ts) )
    }

    type TypeNonGeneric = CJsonTuple<T::TypeNonGeneric>;

    fn generate_sample_inputs(
        &self,
        CJsonTuple(tys): &Self::TypeNonGeneric,
        mut g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        assert_eq!(tys.len(), self.0.len());
        self.0
            .iter()
            .zip(tys)
            .map(|(v, ty)| v.generate_sample_inputs(ty, g.as_mut()))
            .collect::<Result<_, _>>()
    }
}

impl<T: ValueInProgramSized> ValueInProgramSized for CJsonTupleValueToProgram<T> {
    fn to_expr(&self) -> impl IntoTokens {
        let ts = IterTokens(self.0.iter().map(|v| {
            let v = v.to_expr();
            quote!(#v ,)
        }));
        quote!( (#ts) )
    }
}

impl<V: ValueSized> ValueSized for CJsonTuple<V> {
    type TypeSized = Self::Type;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V> + ValueInProgramSized<TypeNonGeneric = <Self::Type as Type>::NonGeneric>
    {
        CJsonTupleValueToProgram(
            self.0
                .iter()
                .zip(ty.0.iter())
                .map(|(v, ty)| v.value_sized_to_program(ty, ctx.as_mut()))
                .collect(),
        )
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
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
        CJsonTupleValueToProgram(
            self.0
                .iter()
                .map(|v| v.value_not_from_input_sized_to_program())
                .collect(),
        )
    }
}

pub(crate) struct TupleTypeToProgram<T>(T);
pub(crate) struct TupleValueToProgram<T>(T);

impl<
    T1: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>,
    T2: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>,
> TypeInProgram for TupleTypeToProgram<(T1, T2)>
{
    type TypeNonGeneric = Tuple<(T1::TypeNonGeneric, T2::TypeNonGeneric)>;
    fn to_ty(&self) -> impl IntoTokens {
        let Self((a, b)) = self;
        let a = a.to_ty();
        let b = b.to_ty();
        quote!( (#a, #b,) )
    }
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        mut g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<super::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        let Self((a, b)) = self;
        let a = a.generate_sample_inputs(g.as_mut())?.into_owned();
        let b = b.generate_sample_inputs(g.as_mut())?.into_owned();
        Ok(Tuple((a, b)).into())
    }
}

impl<T1: ValueInProgramSized, T2: ValueInProgramSized> ValueInProgram
    for TupleValueToProgram<(T1, T2)>
{
    fn ty(&self) -> impl IntoTokens {
        let Self((a, b)) = self;
        let a = a.ty();
        let b = b.ty();
        quote!( (#a, #b,) )
    }
    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        let Self((a, b)) = self;
        let a = a.to_serde_expr();
        let b = b.to_serde_expr();
        quote!( (#a, #b,) )
    }

    type TypeNonGeneric = Tuple<(T1::TypeNonGeneric, T2::TypeNonGeneric)>;

    fn generate_sample_inputs(
        &self,
        Tuple((ty_a, ty_b)): &Self::TypeNonGeneric,
        mut g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        let Self((a, b)) = self;
        () = a.generate_sample_inputs(ty_a, g.as_mut())?;
        () = b.generate_sample_inputs(ty_b, g.as_mut())?;
        Ok(())
    }
}

impl<T1: ValueInProgramSized, T2: ValueInProgramSized> ValueInProgramSized
    for TupleValueToProgram<(T1, T2)>
{
    fn to_expr(&self) -> impl IntoTokens {
        let Self((a, b)) = self;
        let a = a.to_expr();
        let b = b.to_expr();
        quote!( (#a, #b,) )
    }
}

impl<T1: TypeSized, T2: TypeSized> Type for Tuple<(T1, T2)> {
    type NonGeneric = Tuple<(T1::NonGeneric, T2::NonGeneric)>;
    type ValueMaybeFromInput =
        ValueTopLevelMaybeFromInput<Tuple<(T1::ValueMaybeFromInput, T2::ValueMaybeFromInput)>>;
    type TypeToProgram<'a>
        = TupleTypeToProgram<(T1::TypeToProgram<'a>, T2::TypeToProgram<'a>)>
    where
        Self: 'a;
    fn type_to_program(&self, mut ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
        let Self((a, b)) = self;
        let a = a.type_to_program(ctx.as_mut());
        let b = b.type_to_program(ctx.as_mut());
        TupleTypeToProgram((a, b))
    }
    impl_type_for_sized! {}
}

impl<T1: TypeSized, T2: TypeSized> TypeSized for Tuple<(T1, T2)> {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl<T1: TypeNonGenericSized, T2: TypeNonGenericSized> TypeNonGeneric for Tuple<(T1, T2)> {
    type ValueNotFromInput = Tuple<(T1::ValueNotFromInput, T2::ValueNotFromInput)>;
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        let Self((a, b)) = self;
        let a = a.type_non_generic_to_program();
        let b = b.type_non_generic_to_program();
        TupleTypeToProgram((a, b))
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

    fn generate_value_of_type(
        ty: &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        let Tuple((t1, t2)) = ty;

        Ok(Self((
            T1::generate_value_of_type(t1, limit, cx)?,
            T2::generate_value_of_type(t2, limit, cx)?,
        )))
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        let Tuple((t1, t2)) = self;
        () = t1.mutate_without_mutating_type(limit, mutations)?;
        () = t2.mutate_without_mutating_type(limit, mutations)?;
        Ok(())
    }

    impl_pointer_value_to_program! {'_, T1, T2}
}
impl<T1: ValueSized, T2: ValueSized> ValueSized for Tuple<(T1, T2)> {
    type TypeSized = Self::Type;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, T1, T2> + ValueInProgramSized<TypeNonGeneric = <Self::Type as Type>::NonGeneric>
    {
        let Self((a, b)) = self;
        let a = a.value_sized_to_program(&ty.0.0, ctx.as_mut());
        let b = b.value_sized_to_program(&ty.0.1, ctx.as_mut());
        TupleValueToProgram((a, b))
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
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
        let Self((a, b)) = self;
        let a = a.value_not_from_input_sized_to_program();
        let b = b.value_not_from_input_sized_to_program();
        TupleValueToProgram((a, b))
    }
}
