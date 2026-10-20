use std::{assert_matches, cell::RefCell, marker::PhantomData, rc::Rc};

use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    program::{ConcreteTypes, DefinedGenericType, ProgramContext},
    traits::{Trait, TraitSized},
    types::{Type, TypeNonGeneric, TypeNonGenericSized},
    values::{Value, ValueNotFromInput},
};

mod mutate;

pub(crate) trait DefineBounds: 'static {
    fn define_bounds(ctx: &mut ProgramContext) -> impl use<Self> + IntoTokens;

    type ConcreteTypes: TypeNonGeneric;

    type DefineSizedBounds: DefineSizedBounds;
}

pub(crate) trait DefineSizedBounds:
    DefineBounds<ConcreteTypes = Self::ConcreteTypesSized, DefineSizedBounds = Self>
{
    type ConcreteTypesSized: TypeNonGenericSized;
}

impl<T: Trait> DefineBounds for T {
    fn define_bounds(_: &mut ProgramContext) -> impl use<T> + IntoTokens {
        T::trait_bounds()
    }
    type ConcreteTypes = <T::Types as Type>::NonGeneric;
    type DefineSizedBounds = T::TraitSized;
}

impl<T: TraitSized> DefineSizedBounds for T {
    type ConcreteTypesSized = Self::ConcreteTypes;
}

#[derive(Debug)]
pub(crate) struct GenericType<B: DefineBounds> {
    bounds: PhantomData<B>,
    inner: Rc<RefCell<GenericTypeInner>>,
}

impl<B: DefineBounds> Clone for GenericType<B> {
    fn clone(&self) -> Self {
        Self {
            bounds: self.bounds,
            inner: self.inner.clone(),
        }
    }
}

impl<'a, B: DefineBounds> Arbitrary<'a> for GenericType<B> {
    fn arbitrary(_: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self::new())
    }
    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        (0, Some(0))
    }
}

#[derive(Debug, Default)]
enum GenericTypeInner {
    #[default]
    NotDefined,
    Defined(DefinedGenericType),
}

impl<B: DefineBounds> GenericType<B> {
    fn new() -> Self {
        Self {
            bounds: PhantomData,
            inner: Default::default(),
        }
    }

    pub(crate) fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, B> + IntoTokens {
        {
            let inner = &*self.inner.borrow();
            match inner {
                GenericTypeInner::NotDefined => {}
                GenericTypeInner::Defined(defined) => return defined.name().clone(),
            }
        }

        let defined = ctx.define_generic_type::<B>();
        let inner = &mut *self.inner.borrow_mut();
        assert_matches!(inner, GenericTypeInner::NotDefined);
        let name = defined.name().clone();
        *inner = GenericTypeInner::Defined(defined);
        name
    }

    pub(crate) fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a ConcreteTypes,
    ) -> &'a <B::ConcreteTypes as Type>::NonGeneric {
        let ty_index = {
            let inner = self.inner.borrow();
            let ty = match &*inner {
                GenericTypeInner::NotDefined => panic!("generic type not defined yet"),
                GenericTypeInner::Defined(ty) => ty,
            };
            ty.index()
        };

        cts.get_concrete_type(ty_index)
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

#[derive(Debug, Arbitrary)]
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct InputTypesOfGeneric<B: DefineBounds>(GenericType<B>);

impl<B: DefineBounds> Clone for InputTypesOfGeneric<B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<B: DefineBounds> InputTypesOfGeneric<B> {
    pub(crate) fn ty_non_input(&self) -> &GenericType<B> {
        &self.0
    }
    pub(crate) fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, B> + IntoTokens {
        let tp = self.0.to_program(ctx);

        quote!( <#tp as ::cjson_fuzz_tests::TypeFromInput>::InputType )
    }

    pub(crate) fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a ConcreteTypes,
    ) -> <B::ConcreteTypes as TypeNonGeneric>::TopLevelInputTypeNonGeneric {
        let tp = self.0.get_concrete_type_in(cts);
        tp.type_into_top_level_input()
    }

    pub(crate) fn to_non_input_generic_type(&self) -> GenericType<B> {
        self.0.clone()
    }
}
