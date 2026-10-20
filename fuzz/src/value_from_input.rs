use std::{assert_matches, cell::RefCell, rc::Rc};

use arbitrary::Arbitrary;
use proc_macro2::Ident;
use typed_quote::{IntoTokens, quote};

use crate::{
    generic_type::{DefineBounds, DefineSizedBounds, GenericType, InputTypesOfGeneric},
    never_type::{DefineNeverType, NeverType},
    program::{ProgramContext, SampledValue},
    types::{Type, TypeNonGeneric, TypeSized},
    values::{Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

pub(crate) trait TypeOfValueFromInput {}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[mutatis(default_mutate = false)]
#[arbitrary(bound = "T: TypeSized")]
pub(crate) struct ValueFromInput<T: TypeSized> {
    ty: T,
    #[mutatis(ignore)]
    inner: Rc<RefCell<Inner>>,
}

impl<T: TypeSized<DefaultMutate = DM>, DM: Default + mutatis::Generate<T>> ::mutatis::DefaultMutate
    for ValueFromInput<T>
{
    type DefaultMutate = ValueFromInputMutator<T, DM>;
}

impl<T: TypeSized> ValueFromInput<T> {
    pub(crate) fn new(ty: T) -> ValueFromInput<T> {
        Self {
            ty,
            inner: Default::default(),
        }
    }

    pub(crate) fn as_type(&self) -> &T {
        &self.ty
    }
}

impl<T: TypeSized> Value for ValueFromInput<T> {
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

    crate::values::impl_pointer_value_to_program! {'_, T}
}

impl<T: TypeSized> ValueSized for ValueFromInput<T> {
    type TypeSized = T;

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

                let val =
                    <<T::NonGeneric as TypeNonGeneric>::ValueNotFromInput>::arbitrary_value_of_type(
                        &ty, u,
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

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "B: DefineSizedBounds")]
pub(crate) struct ValueFromInputOfTrait<B: DefineSizedBounds> {
    ty: GenericType<B>,
    #[mutatis(ignore)]
    inner: Rc<RefCell<Inner>>,
}

impl<B: DefineSizedBounds> ValueFromInputOfTrait<B> {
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

    pub(crate) fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, B> + IntoTokens {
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
            let ty: GenericType<B::DefineSizedBounds> = self.ty.clone();
            Box::new(move |cts: &_, u: &mut arbitrary::Unstructured<'_>| {
                type CTS<B> = <B as DefineSizedBounds>::ConcreteTypesSized;
                type VN<B> = <CTS<B> as TypeNonGeneric>::ValueNotFromInput;

                let ty: &B::ConcreteTypesSized = ty.get_concrete_type_in(cts);

                let val = <VN<B> as Value>::arbitrary_value_of_type(&ty, u)?;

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

    pub(crate) fn ref_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let arg = self.to_program(ctx);
        quote!( &#arg )
    }
    pub(crate) fn box_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let arg = self.to_program(ctx);
        quote!( Box::new(#arg) )
    }
    pub(crate) fn rc_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let arg = self.to_program(ctx);
        quote!( ::std::rc::Rc::new(#arg) )
    }
    pub(crate) fn arc_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let arg = self.to_program(ctx);
        quote!( ::std::sync::Arc::new(#arg) )
    }
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct ValueFromInputOfTraitMaybeSized<B: DefineBounds> {
    ty: GenericType<B>,
    #[mutatis(ignore)]
    inner: Rc<RefCell<Inner>>,
}

impl<B: DefineBounds> ValueFromInputOfTraitMaybeSized<B> {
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
        self.ref_value_to_program(ctx)
    }

    pub(crate) fn ref_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let tp = self.ty.to_program(ctx);
        let arg = self.get_arg_name(ctx);

        quote!( ::std::borrow::Borrow::<#tp>::borrow(&#arg) )
    }
    pub(crate) fn box_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let tp = self.ty.to_program(ctx);
        let arg = self.get_arg_name(ctx);

        quote!( ::std::convert::Into::<::std::boxed::Box<#tp>>::into(#arg) )
    }
    pub(crate) fn rc_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let tp = self.ty.to_program(ctx);
        let arg = self.get_arg_name(ctx);

        quote!( ::std::convert::Into::<::std::rc::Rc<#tp>>::into(#arg) )
    }
    pub(crate) fn arc_value_to_program(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, B> + IntoTokens {
        let tp = self.ty.to_program(ctx);
        let arg = self.get_arg_name(ctx);

        quote!( ::std::convert::Into::<::std::sync::Arc<#tp>>::into(#arg) )
    }

    fn get_arg_name(&self, ctx: &mut ProgramContext) -> Ident {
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
        let arg = ctx.define_arg(
            quote!( <#ty as ::cjson_fuzz_tests::TypeFromInput>::InputType ).into_token_stream2(),
            {
                let ty: GenericType<B> = self.ty.clone();
                Box::new(move |cts: &_, u: &mut arbitrary::Unstructured<'_>| {
                    type CTS<B> = <B as DefineBounds>::ConcreteTypes;
                    type InputType<B> = <CTS<B> as TypeNonGeneric>::TopLevelInputTypeNonGeneric;
                    type InputTypeValue<B> = <InputType<B> as TypeNonGeneric>::ValueNotFromInput;

                    let ty: &B::ConcreteTypes = ty.get_concrete_type_in(cts);

                    let ty_input: InputType<B> =
                        <B::ConcreteTypes as Type>::type_into_top_level_input(ty);

                    let val = <InputTypeValue<B> as Value>::arbitrary_value_of_type(&ty_input, u)?;

                    let ts = val
                        .value_not_from_input_to_into_tokens()
                        .into_token_stream2();
                    Ok(SampledValue {
                        value: ts,
                        contains_unreachable_value: val.is_unreachable(),
                    })
                })
            },
        );
        *inner = Inner::Defined(arg.clone());
        arg
    }
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: DefineNeverType")]
pub(crate) struct NeverValueFromInput<T: DefineNeverType> {
    ty: T,
    #[mutatis(ignore)]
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

    crate::values::impl_pointer_value_to_program! {'_, T}
}

impl<T: DefineNeverType> ValueSized for NeverValueFromInput<T> {
    type TypeSized = NeverType<T>;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
        ctx.define_arg_of_never_type(self.ty.ty().into_token_stream2())
    }
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct ValueFromInputOfTraitInputTypes<B: DefineBounds> {
    ty: InputTypesOfGeneric<B>,
    #[mutatis(ignore)]
    inner: Rc<RefCell<Inner>>,
}

impl<B: DefineBounds> ValueFromInputOfTraitInputTypes<B> {
    pub(crate) fn new(ty: InputTypesOfGeneric<B>) -> Self {
        Self {
            ty,
            inner: Default::default(),
        }
    }
    pub(crate) fn ty(&self) -> &InputTypesOfGeneric<B> {
        &self.ty
    }
    pub(crate) fn to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, B> + IntoTokens {
        let val = self.get_arg_name(ctx);
        quote!( &#val )
    }
    pub(crate) fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, B> + IntoTokens {
        self.get_arg_name(ctx)
    }

    fn get_arg_name(&self, ctx: &mut ProgramContext) -> Ident {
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
        let arg = ctx.define_arg(
            quote!( <#ty as ::cjson_fuzz_tests::TypeFromInput>::InputType ).into_token_stream2(),
            {
                let ty = self.ty.clone();
                Box::new(move |cts: &_, u: &mut arbitrary::Unstructured<'_>| {
                    type CTS<B> = <B as DefineBounds>::ConcreteTypes;
                    type InputType<B> = <CTS<B> as TypeNonGeneric>::TopLevelInputTypeNonGeneric;
                    type InputTypeValue<B> = <InputType<B> as TypeNonGeneric>::ValueNotFromInput;

                    let ty_input: InputType<B> = ty.get_concrete_type_in(cts);

                    let val = <InputTypeValue<B> as Value>::arbitrary_value_of_type(&ty_input, u)?;

                    let ts = val
                        .value_not_from_input_to_into_tokens()
                        .into_token_stream2();
                    Ok(SampledValue {
                        value: ts,
                        contains_unreachable_value: val.is_unreachable(),
                    })
                })
            },
        );
        *inner = Inner::Defined(arg.clone());
        arg
    }
}
