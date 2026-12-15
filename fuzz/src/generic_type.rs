use std::marker::PhantomData;

use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    default_mutator::{DefaultMutateWithNoLimit, GenerateWithNoLimit, MutateWithNoLimit},
    program::{DefinedGenericType, GeneratingSampleInputs, ProgramContext},
    traits::{Trait, TraitSized},
    types::{GeneratedGenericType, Type, TypeInProgram, TypeNonGeneric, TypeNonGenericSized},
};

pub(crate) trait DefineBounds: 'static {
    fn define_bounds(ctx: ProgramContext<'_, '_>) -> impl use<Self> + IntoTokens;

    type ConcreteTypes: TypeNonGeneric;

    type DefineSizedBounds: DefineSizedBounds;
}

pub(crate) trait DefineSizedBounds:
    DefineBounds<ConcreteTypes = Self::ConcreteTypesSized, DefineSizedBounds = Self>
{
    type ConcreteTypesSized: TypeNonGenericSized;
}

impl<T: Trait> DefineBounds for T {
    fn define_bounds(_: ProgramContext<'_, '_>) -> impl use<T> + IntoTokens {
        T::trait_bounds()
    }
    type ConcreteTypes = <T::Types as Type>::NonGeneric;
    type DefineSizedBounds = T::TraitSized;
}

impl<T: TraitSized> DefineSizedBounds for T {
    type ConcreteTypesSized = Self::ConcreteTypes;
}

#[derive(Debug, ::mutatis::Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct GenericType<B: DefineBounds> {
    #[mutatis(ignore)]
    #[borsh(skip)]
    bounds: PhantomData<B>,
}

impl<B: DefineBounds> PartialEq for GenericType<B> {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

impl<B: DefineBounds> Clone for GenericType<B> {
    fn clone(&self) -> Self {
        Self {
            bounds: self.bounds,
        }
    }
}

impl<'a, B: DefineBounds> Arbitrary<'a> for GenericType<B> {
    fn arbitrary(_: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self::new())
    }
    fn size_hint(_depth: usize) -> (usize, Option<usize>) {
        (0, Some(0))
    }
}

#[derive(Debug, Default)]
enum GenericTypeInner {
    #[default]
    NotDefined,
    Defined(DefinedGenericType),
}

pub(crate) struct GenericTypeToProgram<B: DefineBounds>(DefinedGenericType, PhantomData<B>);

impl<B: DefineBounds> TypeInProgram for GenericTypeToProgram<B> {
    fn to_ty(&self) -> impl IntoTokens {
        self.0.name()
    }
    type TypeNonGeneric = B::ConcreteTypes;
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        mut g: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        let ty = g.generate::<Self::TypeNonGeneric>()?;
        let ty = g.generate_sample_generic_type(self.0.index(), ty);
        let ty = GeneratedGenericType::BorrowedFromContext(ty);
        Ok(ty)
    }
}

impl<B: DefineBounds> GenericType<B> {
    pub(crate) fn new() -> Self {
        Self {
            bounds: PhantomData,
        }
    }

    pub(crate) fn to_program(&self, mut ctx: ProgramContext<'_, '_>) -> GenericTypeToProgram<B> {
        let defined = ctx.define_generic_type::<B>();
        GenericTypeToProgram(defined, PhantomData)
    }

    pub(crate) fn to_input_types(&self) -> InputTypesOfGeneric<B> {
        InputTypesOfGeneric(self.clone())
    }
}

impl<B: DefineSizedBounds> GenericType<B> {
    #[cfg(remove)]
    pub(crate) fn with_maybe_sized_bounds(&self) -> GenericType<B::DefineMaybeSizedBounds> {
        GenericType {
            bounds: PhantomData,
            inner: self.inner.clone(),
        }
    }
}

#[derive(
    //
    Debug,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct InputTypesOfGeneric<B: DefineBounds>(
    #[borsh(bound(serialize = "", deserialize = ""))] GenericType<B>,
);

impl<B: DefineBounds> PartialEq for InputTypesOfGeneric<B> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<B: DefineBounds> Clone for InputTypesOfGeneric<B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

pub(crate) struct InputTypesOfGenericToProgram<B: DefineBounds>(GenericTypeToProgram<B>);

impl<B: DefineBounds> TypeInProgram for InputTypesOfGenericToProgram<B> {
    fn to_ty(&self) -> impl IntoTokens {
        let t = self.0.to_ty();
        quote!( <#t as ::cjson_fuzz_tests::TypeFromInput>::InputType )
    }
    type TypeNonGeneric = <B::ConcreteTypes as TypeNonGeneric>::TopLevelInputTypeNonGeneric;
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        mut g: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        let ty = g.generate::<Self::TypeNonGeneric>()?;
        let ty = g.generate_sample_generic_type(self.0.0.index(), ty);
        let ty = GeneratedGenericType::BorrowedFromContext(ty);
        Ok(ty)
    }
}

impl<B: DefineBounds> InputTypesOfGeneric<B> {
    pub(crate) fn ty_non_input(&self) -> &GenericType<B> {
        &self.0
    }
    pub(crate) fn to_program(
        &self,
        ctx: ProgramContext<'_, '_>,
    ) -> InputTypesOfGenericToProgram<B> {
        let t = self.0.to_program(ctx);
        InputTypesOfGenericToProgram(t)
    }

    pub(crate) fn to_non_input_generic_type(&self) -> GenericType<B> {
        self.0.clone()
    }
}

impl<B: DefineBounds> MutateWithNoLimit for GenericTypeMutator<B> {}
impl<B: DefineBounds> GenerateWithNoLimit for GenericTypeMutator<B> {}
impl<B: DefineBounds> DefaultMutateWithNoLimit for GenericType<B> {}

impl<B: DefineBounds> MutateWithNoLimit for InputTypesOfGenericMutator<B> {}
impl<B: DefineBounds> GenerateWithNoLimit for InputTypesOfGenericMutator<B> {}
impl<B: DefineBounds> DefaultMutateWithNoLimit for InputTypesOfGeneric<B> {}
