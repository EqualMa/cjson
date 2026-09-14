use std::{assert_matches, cell::RefCell, marker::PhantomData, rc::Rc};

use arbitrary::Arbitrary;
use typed_quote::IntoTokens;

use crate::{
    program::{ConcreteTypes, DefinedGenericType, ProgramContext},
    traits::Trait,
    types::{Type, TypeNonGeneric},
};

pub(crate) trait DefineBounds: 'static {
    fn define_bounds(ctx: &mut ProgramContext) -> impl use<Self> + IntoTokens;

    type ConcreteTypes: TypeNonGeneric;
}

impl<T: Trait> DefineBounds for T {
    fn define_bounds(_: &mut ProgramContext) -> impl use<T> + IntoTokens {
        T::trait_bounds()
    }
    type ConcreteTypes = <T::Types as Type>::NonGeneric;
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
        Ok(Self {
            bounds: PhantomData,
            inner: Default::default(),
        })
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
}
