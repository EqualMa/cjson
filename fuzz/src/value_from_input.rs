use std::{assert_matches, cell::RefCell, rc::Rc};

use arbitrary::Arbitrary;
use proc_macro2::Ident;
use typed_quote::{IntoTokens, quote};

use crate::{
    generic_type::{DefineBounds, GenericType},
    never_type::{DefineNeverType, NeverType},
    program::{ProgramContext, SampledValue},
    types::{Type, TypeNonGeneric},
    values::{Value, ValueNotFromInput},
};

#[derive(Debug, Clone, Arbitrary)]
#[arbitrary(bound = "T: Type")]
pub(crate) struct ValueFromInput<T: Type> {
    ty: T,
    inner: Rc<RefCell<Inner>>,
}

impl<T: Type> ValueFromInput<T> {
    pub(crate) fn new(ty: T) -> ValueFromInput<T> {
        Self {
            ty,
            inner: Default::default(),
        }
    }
}

impl<T: Type> Value for ValueFromInput<T> {
    type Type = T;
    fn ty(&self) -> Self::Type {
        self.ty.clone()
    }

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        _: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(Self::new(ty.clone()))
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        let val = self.value_to_program(ctx);
        quote!( &#val )
    }

    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        {
            let inner = &*self.inner.borrow();
            match inner {
                Inner::NotDefined => {}
                Inner::Defined(ident) => return ident.clone(),
            }
        }

        let ty = self.ty.type_to_program(ctx);

        let inner = &mut *self.inner.borrow_mut();
        assert_matches!(inner, Inner::NotDefined);
        let arg = ctx.define_arg(ty.into_token_stream2(), {
            let ty: T = self.ty.clone();
            Box::new(move |cts: &_, u: &mut arbitrary::Unstructured<'_>| {
                let ty: std::borrow::Cow<T::NonGeneric> = ty.get_concrete_type_in(cts);

                type V<TNG> = <TNG as TypeNonGeneric>::ValueNotFromInput;

                let val = <V<T::NonGeneric> as Value>::arbitrary_value_of_type(&ty, u)?;
                let ts = val
                    .value_not_from_input_to_into_tokens()
                    .into_token_stream2();
                Ok(SampledValue {
                    value: ts,
                    contains_unreachable_value: val.is_unreachable(),
                })
            })
        });
        *inner = Inner::Defined(arg.clone());
        arg
    }
}

#[derive(Debug, Default)]
enum Inner {
    #[default]
    NotDefined,
    Defined(Ident),
}

impl Arbitrary<'_> for Inner {
    fn arbitrary(_: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        Ok(Self::NotDefined)
    }
    fn size_hint(_depth: usize) -> (usize, Option<usize>) {
        (0, Some(0))
    }
}

#[derive(Debug, Clone, Arbitrary)]
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct ValueFromInputOfTrait<B: DefineBounds> {
    ty: GenericType<B>,
    inner: Rc<RefCell<Inner>>,
}

impl<B: DefineBounds> ValueFromInputOfTrait<B> {
    pub(crate) fn new(ty: GenericType<B>) -> Self {
        Self {
            ty,
            inner: Default::default(),
        }
    }

    pub(crate) fn ty(&self) -> &GenericType<B> {
        &self.ty
    }

    pub(crate) fn to_serde(&self, ctx: &mut ProgramContext) -> impl IntoTokens {
        let val = self.to_program(ctx);
        quote!( &#val )
    }

    pub(crate) fn to_program(&self, ctx: &mut ProgramContext) -> impl IntoTokens {
        {
            let inner = &*self.inner.borrow();
            match inner {
                Inner::NotDefined => {}
                Inner::Defined(ident) => return ident.clone(),
            }
        }

        let ty = self.ty.to_program(ctx);

        let inner = &mut *self.inner.borrow_mut();
        assert_matches!(inner, Inner::NotDefined);
        let arg = ctx.define_arg(ty.into_token_stream2(), {
            let ty: GenericType<B> = self.ty.clone();
            Box::new(move |cts: &_, u: &mut arbitrary::Unstructured<'_>| {
                let ty: &<B::ConcreteTypes as Type>::NonGeneric = ty.get_concrete_type_in(cts);

                type V<TNG> = <TNG as TypeNonGeneric>::ValueNotFromInput;

                let val =
                    <V<<B::ConcreteTypes as Type>::NonGeneric> as Value>::arbitrary_value_of_type(
                        ty, u,
                    )?;
                let ts = val
                    .value_not_from_input_to_into_tokens()
                    .into_token_stream2();
                Ok(SampledValue {
                    value: ts,
                    contains_unreachable_value: val.is_unreachable(),
                })
            })
        });
        *inner = Inner::Defined(arg.clone());
        arg
    }
}

#[derive(Debug, Clone, Arbitrary)]
#[arbitrary(bound = "T: DefineNeverType")]
pub(crate) struct NeverValueFromInput<T: DefineNeverType> {
    ty: T,
    inner: Rc<RefCell<Inner>>,
}

impl<T: DefineNeverType> NeverValueFromInput<T> {
    pub(crate) fn new(ty: T) -> Self {
        Self {
            ty,
            inner: Default::default(),
        }
    }
}

impl<T: DefineNeverType> Value for NeverValueFromInput<T> {
    type Type = NeverType<T>;

    fn ty(&self) -> Self::Type {
        NeverType(self.ty.clone())
    }

    fn arbitrary_value_of_type(
        NeverType(ty): &Self::Type,
        _: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(Self::new(ty.clone()))
    }

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        let val = self.value_to_program(ctx);
        quote!( &#val )
    }

    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        ctx.define_arg_of_never_type(self.ty.ty().into_token_stream2())
    }
}
