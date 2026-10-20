use ::mutatis::DefaultMutate;
use arbitrary::Arbitrary;
use mutatis::{Generate, Mutate};
use proc_macro2::{Literal, TokenStream};
use typed_quote::{IntoTokens, quote};

use crate::{
    common_traits::CommonTraits,
    program::ProgramContext,
    types::{
        CJsonEither, ExternEither, Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto,
        TypeNonGenericSized, TypeOfOption, TypeSized,
    },
    utils::impl_many,
    value_from_input::ValueFromInput,
};

#[cfg(remove)]
pub(crate) mod value;

macro_rules! impl_pointer_value_to_program {
    ($($captures:tt)*) => {
        fn ref_value_to_program(&self, ctx: &mut crate::program::ProgramContext) -> impl use<$($captures)*> + IntoTokens {
            let this = self.value_to_program(ctx);
            ::typed_quote::quote!( &(#this) )
        }
        fn box_value_to_program(&self, ctx: &mut crate::program::ProgramContext) -> impl use<$($captures)*> + IntoTokens {
            let this = self.value_to_program(ctx);
            ::typed_quote::quote!( Box::new(#this) )
        }
        fn rc_value_to_program(&self, ctx: &mut crate::program::ProgramContext) -> impl use<$($captures)*> + IntoTokens {
            let this = self.value_to_program(ctx);
            ::typed_quote::quote!( ::std::rc::Rc::new(#this) )
        }
        fn arc_value_to_program(&self, ctx: &mut crate::program::ProgramContext) -> impl use<$($captures)*> + IntoTokens {
            let this = self.value_to_program(ctx);
            ::typed_quote::quote!( ::std::sync::Arc::new(#this) )
        }
    };
}

macro_rules! impl_pointer_value_not_from_input_to_into_tokens {
    () => {
        fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let this = self.value_not_from_input_to_into_tokens();
            ::typed_quote::quote!(&(#this))
        }

        fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let this = self.value_not_from_input_to_into_tokens();
            ::typed_quote::quote!(Box::new(#this))
        }
        fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let this = self.value_not_from_input_to_into_tokens();
            ::typed_quote::quote!(::std::rc::Rc::new(#this))
        }
        fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let this = self.value_not_from_input_to_into_tokens();
            ::typed_quote::quote!(::std::sync::Arc::new(#this))
        }
    };
}

pub(crate) use {impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program};

pub(crate) trait Value:
    CommonTraits + mutatis::DefaultMutate<DefaultMutate: mutatis::Generate<Self>>
{
    type Type: Type;

    fn ty(&self) -> Self::Type;

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self>;

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn value_to_serde_json_value(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_, Self> + IntoTokens {
        let val = self.value_to_serde(ctx);
        quote!( ::serde_json::to_value(&(#val)).unwrap() )
    }

    fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
}

pub(crate) trait ValueSized: Value<Type = Self::TypeSized> {
    type TypeSized: TypeSized;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
}

#[cfg(remove)]
pub(crate) trait ValueMaybeSized: CommonTraits {
    type TypeMaybeSized: Type;
    fn ty_maybe_sized(&self) -> Self::TypeMaybeSized;
    fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
    fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
}

#[cfg(remove)]
impl<V: Value> ValueMaybeSized for V {
    type TypeMaybeSized = V::Type;
    fn ty_maybe_sized(&self) -> Self::TypeMaybeSized {
        self.ty()
    }
    fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!( &(#this) )
    }
    fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(Box::new(#this))
    }
    fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(::std::rc::Rc::new(#this))
    }
    fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(::std::sync::Arc::new(#this))
    }
}

pub(crate) trait ValueNotFromInput: Value<Type = Self::TypeNonGeneric> {
    type TypeNonGeneric: TypeNonGeneric;
    fn is_unreachable(&self) -> bool;
    fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens;
    fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens;
    fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens;
    fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens;
}

pub(crate) trait ValueNotFromInputSized:
    Value<Type = Self::TypeNonGenericSized>
    + ValueSized<TypeSized = Self::TypeNonGenericSized>
    + ValueNotFromInput<TypeNonGeneric = Self::TypeNonGenericSized>
{
    type TypeNonGenericSized: TypeNonGenericSized;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens;
}

#[derive(
    Debug, Clone, Copy, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize,
)]
pub(crate) enum JsonNumber {
    Int(Int),
    FiniteFloat(FiniteFloat),
}
impl JsonNumber {
    pub(crate) fn to_literal_suffixed(self) -> Literal {
        match self {
            JsonNumber::Int(int) => int.to_literal_suffixed(),
            JsonNumber::FiniteFloat(ff) => ff.to_literal_suffixed(), // TODO: does this work?
        }
    }
}

#[derive(
    Debug, Clone, Copy, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize,
)]
pub(crate) enum Int {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    Isize(isize),
    I128(i128),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    Usize(usize),
    U128(u128),
}

impl Int {
    pub(crate) fn to_literal_suffixed(self) -> Literal {
        match self {
            Int::I8(this) => Literal::i8_suffixed(this),
            Int::I16(this) => Literal::i16_suffixed(this),
            Int::I32(this) => Literal::i32_suffixed(this),
            Int::I64(this) => Literal::i64_suffixed(this),
            Int::Isize(this) => Literal::isize_suffixed(this),
            Int::I128(this) => Literal::i128_suffixed(this),
            Int::U8(this) => Literal::u8_suffixed(this),
            Int::U16(this) => Literal::u16_suffixed(this),
            Int::U32(this) => Literal::u32_suffixed(this),
            Int::U64(this) => Literal::u64_suffixed(this),
            Int::Usize(this) => Literal::usize_suffixed(this),
            Int::U128(this) => Literal::u128_suffixed(this),
        }
    }
}

#[derive(
    Debug, Clone, Copy, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize,
)]
pub(crate) enum Float {
    F32(f32),
    F64(f64),
}

impl Float {
    fn is_finite(self) -> bool {
        match self {
            Float::F32(this) => this.is_finite(),
            Float::F64(this) => this.is_finite(),
        }
    }
}

#[derive(Debug, Clone, Copy, ::borsh::BorshSerialize)]
pub(crate) struct FiniteFloat(Float);

impl borsh::BorshDeserialize for FiniteFloat {
    fn deserialize_reader<R: std::io::prelude::Read>(reader: &mut R) -> std::io::Result<Self> {
        let f = Float::deserialize_reader(reader)?;
        if f.is_finite() {
            Ok(Self(f))
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "non-finite float",
            ))
        }
    }
}

mod mutate_finite_float;

impl FiniteFloat {
    pub(crate) fn to_literal_suffixed(self) -> Literal {
        match self.0 {
            Float::F32(ff) => Literal::f32_suffixed(ff),
            Float::F64(ff) => Literal::f64_suffixed(ff),
        }
    }
}

impl<'a> Arbitrary<'a> for FiniteFloat {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self(loop {
            let v = Float::arbitrary(u)?;
            if v.is_finite() {
                break v;
            }
        }))
    }
    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        (Float::size_hint(depth).0, None)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Finite<F>(F);

impl_many!({
    {
        {
            use f32 as F;
            macro_rules! finite_new_method {
                () => {
                    quote!(new_f32)
                };
            }
            macro_rules! ty {
                () => {
                    quote!(f32)
                };
            }
            fn make_literal(v: F) -> Literal {
                Literal::f32_suffixed(v)
            }
        }
        {
            use f64 as F;
            macro_rules! finite_new_method {
                () => {
                    quote!(new_f64)
                };
            }
            macro_rules! ty {
                () => {
                    quote!(f64)
                };
            }
            fn make_literal(v: F) -> Literal {
                Literal::f64_suffixed(v)
            }
        }
    }
    impl Arbitrary<'_> for Finite<F> {
        fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
            Ok(Self(loop {
                let v = F::arbitrary(u)?;
                if v.is_finite() {
                    break v;
                }
            }))
        }
        fn size_hint(depth: usize) -> (usize, Option<usize>) {
            (F::size_hint(depth).0, None)
        }
    }

    #[derive(Default)]
    pub(crate) struct FiniteFloatDefaultMutator;

    impl ::mutatis::DefaultMutate for Finite<F> {
        type DefaultMutate = FiniteFloatDefaultMutator;
    }

    impl ::mutatis::Mutate<Finite<F>> for FiniteFloatDefaultMutator {
        fn mutate(
            &mut self,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut Finite<F>,
        ) -> mutatis::Result<()> {
            ::mutatis::mutators::default::<F>()
                .map(|cx, v: &mut F| {
                    while !v.is_finite() {
                        *v = <<F as ::mutatis::DefaultMutate>::DefaultMutate>::default()
                            .generate(cx)?;
                    }
                    Ok(())
                })
                .proj(|v: &mut Finite<F>| &mut v.0)
                .mutate(mutations, value)
        }
        fn mutation_count(&self, value: &Finite<F>, shrink: bool) -> Option<u32> {
            ::mutatis::mutators::default::<F>().mutation_count(&value.0, shrink)
        }
    }

    impl ::mutatis::Generate<Finite<F>> for FiniteFloatDefaultMutator {
        fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<Finite<F>> {
            let mut m = <<F as ::mutatis::DefaultMutate>::DefaultMutate>::default();
            loop {
                let v = m.generate(context)?;
                if v.is_finite() {
                    return Ok(Finite(v));
                }
            }
        }
    }

    #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
    pub(crate) struct TypeOfFiniteFloat;

    impl Value for Finite<F> {
        type Type = TypeOfFiniteFloat;

        fn ty(&self) -> Self::Type {
            TypeOfFiniteFloat
        }

        fn arbitrary_value_of_type(
            TypeOfFiniteFloat {}: &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            Self::arbitrary(u)
        }

        fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
            self.value_to_program(ctx)
        }

        impl_pointer_value_to_program! {'_}
    }

    impl ValueSized for Finite<F> {
        type TypeSized = Self::Type;
        fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_> + IntoTokens {
            self.value_not_from_input_to_into_tokens()
        }
    }

    impl ValueNotFromInput for Finite<F> {
        type TypeNonGeneric = Self::Type;
        fn is_unreachable(&self) -> bool {
            false
        }

        impl_pointer_value_not_from_input_to_into_tokens! {}
    }

    impl ValueNotFromInputSized for Finite<F> {
        type TypeNonGenericSized = Self::Type;
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let float = make_literal(self.0);
            let new_method = finite_new_method!();
            quote!(::cjson::values::Finite::#new_method(#float).unwrap())
        }
    }

    impl Type for TypeOfFiniteFloat {
        crate::types::impl_type_for_non_generic! {}
        crate::types::impl_type_for_sized! {}
    }

    impl TypeNonGenericIntoTypeWithInto for TypeOfFiniteFloat {}

    impl TypeNonGeneric for TypeOfFiniteFloat {
        type ValueNotFromInput = Finite<F>;
        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let ty = ty!();
            quote!( ::cjson::values::Finite<#ty> )
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl TypeSized for TypeOfFiniteFloat {
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
        type NonGenericSized = Self::NonGeneric;
    }
    impl TypeNonGenericSized for TypeOfFiniteFloat {
        type ValueNotFromInputSized = Self::ValueNotFromInput;
    }
});

#[cfg(todo)]
#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "T: TypeNonGeneric")]
pub(crate) enum ValueMaybeFromInputOfNonGenericType<T: TypeNonGeneric> {
    FromInput(T),
    NotFromInput(T::ValueNotFromInput),
}

#[cfg(todo)]
impl<T: TypeNonGeneric> Value for ValueMaybeFromInputOfNonGenericType<T> {
    type Type = T;

    fn ty(&self) -> Self::Type {
        match self {
            Self::FromInput(ty) => ty.clone(),
            Self::NotFromInput(val) => val.ty(),
        }
    }

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        if u.arbitrary::<bool>()? {
            Ok(Self::FromInput(ty.clone()))
        } else {
            <T::ValueNotFromInput>::arbitrary_value_of_type(ty, u).map(Self::NotFromInput)
        }
    }
}

#[cfg(remove)]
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

    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl IntoTokens {
        let ty = self.ty.type_to_program(ctx).into_token_stream2();
        let arg = ctx.define_arg(ty, {
            let ty: T = self.ty.clone();
            move |u|
            // <T::NonGeneric>
             Self::arbitrary_value_of_type(&ty, u)
        });
    }
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: Value")]
#[mutatis(default_mutate = false)]
pub(crate) enum ValueTopLevelMaybeFromInput<V: Value> {
    TopLevelFromInput(ValueFromInput<<<V as Value>::Type as Type>::TopLevelInputType>),
    TopLevelNotFromInput(V),
}

impl<V: Value> DefaultMutate for ValueTopLevelMaybeFromInput<V> {
    type DefaultMutate = ValueTopLevelMaybeFromInputMutator<
        V,
        <ValueFromInput<<V::Type as Type>::TopLevelInputType> as DefaultMutate>::DefaultMutate,
        <V as DefaultMutate>::DefaultMutate,
    >;
}

impl<V: Value> Value for ValueTopLevelMaybeFromInput<V> {
    type Type = V::Type;
    fn ty(&self) -> Self::Type {
        match self {
            Self::TopLevelFromInput(val) => <V::Type>::type_from_top_level_input(val.as_type()),
            Self::TopLevelNotFromInput(val) => val.ty(),
        }
    }
    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        if u.arbitrary::<bool>()? {
            let ty = <V::Type>::type_into_top_level_input(ty);
            Ok(Self::TopLevelFromInput(ValueFromInput::new(ty)))
        } else {
            V::arbitrary_value_of_type(ty, u).map(Self::TopLevelNotFromInput)
        }
    }
    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(val) => {
                val.value_to_serde(ctx).into_token_stream2()
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(val) => {
                val.value_to_serde(ctx).into_token_stream2()
            }
        }
    }

    fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(val) => {
                let ty = val.as_type().type_to_program(ctx);
                let val = val.value_to_program(ctx);

                quote!( ::std::borrow::Borrow::<#ty>::borrow(&(#val)) ).into_token_stream2()
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(val) => {
                val.ref_value_to_program(ctx).into_token_stream2()
            }
        }
    }

    fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(val) => {
                let ty = val.as_type().type_to_program(ctx);
                let val = val.value_to_program(ctx);

                quote!( ::std::convert::Into::<Box<#ty>>::into(#val) ).into_token_stream2()
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(val) => {
                val.box_value_to_program(ctx).into_token_stream2()
            }
        }
    }

    fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(val) => {
                let ty = val.as_type().type_to_program(ctx);
                let val = val.value_to_program(ctx);

                quote!( ::std::convert::Into::<::std::rc::Rc<#ty>>::into(#val) )
                    .into_token_stream2()
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(val) => {
                val.rc_value_to_program(ctx).into_token_stream2()
            }
        }
    }

    fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(val) => {
                let ty = val.as_type().type_to_program(ctx);
                let val = val.value_to_program(ctx);

                quote!( ::std::convert::Into::<::std::sync::Arc<#ty>>::into(#val) )
                    .into_token_stream2()
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(val) => {
                val.arc_value_to_program(ctx).into_token_stream2()
            }
        }
    }
}

impl<V: ValueSized> ValueSized for ValueTopLevelMaybeFromInput<V> {
    type TypeSized = V::TypeSized;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(val) => {
                val.value_to_program(ctx).into_token_stream2()
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(val) => {
                val.value_to_program(ctx).into_token_stream2()
            }
        }
    }
}

mod impl_bool;

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct ValueOfStr(String);

mod impl_str;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfBox<V: Value>(pub V);

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfRc<V: Value>(pub V);

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfArc<V: Value>(pub V);

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) struct ValueOfCJsonEither<V: ValueSized> {
    pub(crate) ty_other: <V as Value>::Type,
    pub(crate) val: V,
    pub(crate) is_a: bool,
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) struct ValueOfExternEither<V: ValueSized> {
    pub(crate) ty_other: <V as Value>::Type,
    pub(crate) val: V,
    pub(crate) is_a: bool,
}

#[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) enum ValueOfOption<V: ValueSized> {
    Some(V),
    None { ty_some: <V as Value>::Type },
}

mod option;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfRef<V: Value>(pub V);

pub(crate) fn cannot_initiate(msg: &str) -> typed_quote::Never {
    panic!("cannot initiate {msg}")
}
