use arbitrary::Arbitrary;
use proc_macro2::{Literal, TokenStream};
use typed_quote::{IntoTokens, quote};

use crate::{
    common_traits::CommonTraits,
    program::ProgramContext,
    types::{
        CJsonEither, ExternEither, Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto,
        TypeOfOption,
    },
    utils::impl_many,
    value_from_input::ValueFromInput,
};

#[cfg(remove)]
pub(crate) mod value;

pub(crate) trait Value: CommonTraits {
    type Type: Type;

    fn ty(&self) -> Self::Type;

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self>;

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;

    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;

    fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(&(#this))
    }
    fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(Box::new(#this))
    }
    fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(::std::rc::Rc::new(#this))
    }
    fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens {
        let this = self.value_to_program(ctx);
        quote!(::std::sync::Arc::new(#this))
    }
}

pub(crate) trait ValueNotFromInput: Value<Type: TypeNonGeneric> {
    fn is_unreachable(&self) -> bool;

    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens;

    fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let this = self.value_not_from_input_to_into_tokens();
        quote!(&(#this))
    }

    fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let this = self.value_not_from_input_to_into_tokens();
        quote!(Box::new(#this))
    }
    fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let this = self.value_not_from_input_to_into_tokens();
        quote!(::std::rc::Rc::new(#this))
    }
    fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let this = self.value_not_from_input_to_into_tokens();
        quote!(::std::sync::Arc::new(#this))
    }
}

#[derive(Debug, Clone, Copy, Arbitrary)]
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

#[derive(Debug, Clone, Copy, Arbitrary)]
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

#[derive(Debug, Clone, Copy, Arbitrary)]
enum Float {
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

#[derive(Debug, Clone, Copy)]
pub(crate) struct FiniteFloat(Float);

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

    #[derive(Debug, Clone, Copy, Arbitrary)]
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

        fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_> + IntoTokens {
            self.value_not_from_input_to_into_tokens()
        }
    }

    impl ValueNotFromInput for Finite<F> {
        fn is_unreachable(&self) -> bool {
            false
        }
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            let float = make_literal(self.0);
            let new_method = finite_new_method!();
            quote!(::cjson::values::Finite::#new_method(#float).unwrap())
        }
    }

    impl Type for TypeOfFiniteFloat {
        crate::types::impl_type_for_non_generic! {}
    }

    impl TypeNonGenericIntoTypeWithInto for TypeOfFiniteFloat {}

    impl TypeNonGeneric for TypeOfFiniteFloat {
        type ValueNotFromInput = Finite<F>;
        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let ty = ty!();
            quote!( ::cjson::values::Finite<#ty> )
        }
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

#[derive(Debug, Clone, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) enum ValueTopLevelMaybeFromInput<V: Value> {
    TopLevelFromInput(ValueFromInput<V::Type>),
    TopLevelNotFromInput(V),
}

impl<V: Value> Value for ValueTopLevelMaybeFromInput<V> {
    type Type = V::Type;
    fn ty(&self) -> Self::Type {
        match self {
            Self::TopLevelFromInput(val) => val.ty().clone(),
            Self::TopLevelNotFromInput(val) => val.ty(),
        }
    }
    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        if u.arbitrary::<bool>()? {
            Ok(Self::TopLevelFromInput(ValueFromInput::new(ty.clone())))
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

#[derive(Debug, Clone, Arbitrary)]
pub(crate) struct ValueOfStr(String);

mod impl_str;

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfBox<V: Value>(pub V);

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfRc<V: Value>(pub V);

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfArc<V: Value>(pub V);

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfCJsonEither<V: Value> {
    pub(crate) ty_other: V::Type,
    pub(crate) val: V,
    pub(crate) is_a: bool,
}

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfExternEither<V: Value> {
    pub(crate) ty_other: V::Type,
    pub(crate) val: V,
    pub(crate) is_a: bool,
}

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) enum ValueOfOption<V: Value> {
    Some(V),
    None { ty_some: V::Type },
}

mod option;

#[derive(Debug, Clone, Copy, Arbitrary)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfRef<V: Value>(pub V);

mod r#ref;

pub(crate) fn cannot_initiate(msg: &str) -> typed_quote::Never {
    panic!("cannot initiate {msg}")
}
