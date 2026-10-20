use arbitrary::Arbitrary;
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    common_traits::CommonTraits,
    program::ProgramContext,
    traits::Trait,
    utils::impl_many,
    value_from_input::ValueFromInput,
    values::{self, Finite, Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

macro_rules! impl_type_for_non_generic {
    ($(($($captures:tt)*))?) => {
        type NonGeneric = Self;
        type ValueMaybeFromInput = crate::values::ValueTopLevelMaybeFromInput<
            <Self as crate::types::TypeNonGeneric>::ValueNotFromInput,
        >;
        crate::types::impl_type_for_non_generic! {fn $(($($captures)*))?}
    };
    (fn $(($($captures:tt)*))?) => {
        fn type_to_program(
            &self,
            _: &mut crate::program::ProgramContext,
        ) -> impl use<'_, $($($captures)*)?> + ::typed_quote::IntoTokens {
            self.type_non_generic_to_into_tokens()
        }
        fn get_concrete_type_in<'a>(
            &'a self,
            _: &'a crate::program::ConcreteTypes,
        ) -> ::std::borrow::Cow<'a, Self::NonGeneric> {
            ::std::borrow::Cow::Borrowed(self)
        }
    };
}

macro_rules! impl_type_for_sized {
    () => {
        type TopLevelInputType = Self;
        fn type_from_top_level_input(ty: &Self::TopLevelInputType) -> Self {
            ty.clone()
        }
        fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
            self.clone()
        }
    };
}

pub(crate) use {impl_type_for_non_generic, impl_type_for_sized};

#[derive(Debug, Clone, Arbitrary)]
pub(crate) struct Boxed<T>(pub std::boxed::Box<T>);

mod boxed;
mod boxed_mutate;

// TODO: should we rename this to TypeOfRefWithElidedLifetime<T> ?
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: Type")]
pub(crate) struct TypeOfRef<T: Type>(pub T);

pub(crate) trait Type:
    CommonTraits + 'static + mutatis::DefaultMutate<DefaultMutate: mutatis::Generate<Self>>
{
    type ValueMaybeFromInput: Value<Type = Self>;
    type NonGeneric: TypeNonGeneric + TypeNonGenericIntoType<Self>;

    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;

    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a crate::program::ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric>;

    type TopLevelInputType: TypeSized<
            NonGeneric = <Self::NonGeneric as TypeNonGeneric>::TopLevelInputTypeNonGeneric,
            NonGenericSized = <Self::NonGeneric as TypeNonGeneric>::TopLevelInputTypeNonGeneric,
        >;
    fn type_from_top_level_input(ty: &Self::TopLevelInputType) -> Self;
    fn type_into_top_level_input(&self) -> Self::TopLevelInputType;
}

// type TypeOfInput: TypeSized;

pub(crate) trait TypeSized:
    Type<ValueMaybeFromInput = Self::ValueMaybeFromInputSized, NonGeneric = Self::NonGenericSized>
{
    type ValueMaybeFromInputSized: ValueSized<Type = Self, TypeSized = Self>;
    type NonGenericSized: TypeNonGenericSized + TypeNonGenericIntoType<Self>;
}

pub(crate) trait TypeNonGenericIntoType<T: Type<NonGeneric = Self>>: TypeNonGeneric {
    fn type_non_generic_into_type(self) -> T;
}

pub(crate) trait TypeNonGenericIntoTypeWithInto: TypeNonGeneric {}

impl<T: Type<NonGeneric = TNG>, TNG: Into<T> + TypeNonGenericIntoTypeWithInto>
    TypeNonGenericIntoType<T> for TNG
{
    fn type_non_generic_into_type(self) -> T {
        self.into()
    }
}

pub(crate) trait TypeNonGeneric:
    Type<NonGeneric = Self, TopLevelInputType = Self::TopLevelInputTypeNonGeneric>
{
    type ValueNotFromInput: ValueNotFromInput<Type = Self, TypeNonGeneric = Self>;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens;
    type TopLevelInputTypeNonGeneric: TypeNonGenericSized;
}

pub(crate) trait TypeNonGenericSized:
    Type<NonGeneric = Self>
    + TypeNonGeneric<ValueNotFromInput = Self::ValueNotFromInputSized>
    + TypeSized<NonGenericSized = Self>
{
    type ValueNotFromInputSized: ValueNotFromInputSized<Type = Self, TypeNonGeneric = Self, TypeNonGenericSized = Self>;
}

/// Only singleton types included.
///
/// Value from input would be meaningless, because there is only one allowed value.
pub(crate) trait SingletonTypes:
    TypeNonGenericSized<
        ValueMaybeFromInputSized = Self::ValueOfSingletonTypes,
        ValueNotFromInputSized = Self::ValueOfSingletonTypes,
    >
{
    type ValueOfSingletonTypes: ValueNotFromInputSized;
}

macro_rules! define_union_of_raw_types {
    (
        $vis:vis enum $UnionOfRawTypes:ident { $(
            $Variant:ident $variant_body:tt
        ),+ $(,)? }
    ) => {
        #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
        $vis enum $UnionOfRawTypes {$(
            $Variant,
        )+}

        const _: () = {
            impl Type for $UnionOfRawTypes {
                type NonGeneric = Self;
                type ValueMaybeFromInput = ValueOfRawTypesMaybeFromInput;
                impl_type_for_non_generic! {fn}
                impl_type_for_sized! {}
            }

            impl TypeSized for $UnionOfRawTypes {
                type ValueMaybeFromInputSized = ValueOfRawTypesMaybeFromInput;
                type NonGenericSized = Self;
            }

            impl TypeNonGenericIntoTypeWithInto for $UnionOfRawTypes {}

            impl TypeNonGeneric for $UnionOfRawTypes {
                type ValueNotFromInput = ValueOfRawTypesNotFromInput;
                fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$Variant => quote! $variant_body.into_token_stream2(),
                    )+}
                }
                type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
            }

            impl TypeNonGenericSized for $UnionOfRawTypes {
                type ValueNotFromInputSized = ValueOfRawTypesNotFromInput;
            }

            #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
            $vis enum ValueOfRawTypesMaybeFromInput {
                __FromInput(ValueFromInput<$UnionOfRawTypes>),
                $(
                $Variant $variant_body,
                )+
            }

            impl Value for ValueOfRawTypesMaybeFromInput {
                type Type = $UnionOfRawTypes;

                fn ty(&self) -> Self::Type {
                    match self {
                        Self::__FromInput(val) => val.ty(),
                        $(
                        Self::$Variant(_) => $UnionOfRawTypes::$Variant,
                        )+
                    }
                }

                fn arbitrary_value_of_type(
                    ty: &Self::Type,
                    u: &mut arbitrary::Unstructured<'_>,
                ) -> arbitrary::Result<Self> {
                    if u.arbitrary::<bool>()? {
                        return Ok(Self::__FromInput(ValueFromInput::new(*ty)));
                    }
                    ValueOfRawTypesNotFromInput::arbitrary_value_of_type(ty, u)
                        .map(Into::into)
                }

                fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.value_to_serde(ctx).into_token_stream2(),
                        $(
                        Self::$Variant(val) => val.to_rust_code(),
                        )+
                    }
                }

                crate::values::impl_pointer_value_to_program! {'_}
            }
            impl ValueSized for ValueOfRawTypesMaybeFromInput {
                type TypeSized = Self::Type;
                fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.value_to_program(ctx).into_token_stream2(),
                        $(
                        Self::$Variant(val) => val.to_rust_code(),
                        )+
                    }
                }
            }

            #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
            $vis enum ValueOfRawTypesNotFromInput {$(
                $Variant $variant_body,
            )+}

            impl Value for ValueOfRawTypesNotFromInput {
                type Type = $UnionOfRawTypes;

                fn ty(&self) -> Self::Type {
                    match self {$(
                        Self::$Variant(_) => $UnionOfRawTypes::$Variant,
                    )+}
                }

                fn arbitrary_value_of_type(
                    ty: &Self::Type,
                    u: &mut arbitrary::Unstructured<'_>,
                ) -> arbitrary::Result<Self> {
                    match ty {$(
                        $UnionOfRawTypes::$Variant => ::arbitrary::Arbitrary::arbitrary(u)
                            .map(Self::$Variant),
                    )+}
                }

                fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    self.value_to_program(ctx)
                }

                crate::values::impl_pointer_value_to_program! {'_}
            }

            impl ValueSized for ValueOfRawTypesNotFromInput {
                type TypeSized = Self::Type;
                fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    self.value_not_from_input_to_into_tokens()
                }
            }

            impl ValueNotFromInput for ValueOfRawTypesNotFromInput {
                type TypeNonGeneric = Self::Type;
                fn is_unreachable(&self) -> bool {
                    false
                }
                crate::values::impl_pointer_value_not_from_input_to_into_tokens! {}
            }

            impl ValueNotFromInputSized for ValueOfRawTypesNotFromInput {
                type TypeNonGenericSized = Self::Type;
                fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$Variant(this) => this.to_rust_code(),
                    )+}
                }
            }

            impl From<ValueOfRawTypesNotFromInput> for ValueOfRawTypesMaybeFromInput {
                fn from(v: ValueOfRawTypesNotFromInput) -> Self {
                    match v {$(
                        ValueOfRawTypesNotFromInput::$Variant(this) => ValueOfRawTypesMaybeFromInput::$Variant(this),
                    )+}
                }
            }
        };
    };
}

define_union_of_raw_types!(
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
);

define_union_of_raw_types!(
    pub(crate) enum Float {
        F32(f32),
        F64(f64),
    }
);

macro_rules! define_union_of_non_generic_types {
    (
        $vis:vis enum $UnionOfNonGenericTypes:ident { $(
            $Variant:ident($VariantType:ty)
        ),+ $(,)? }
    ) => {
        #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
        $vis enum $UnionOfNonGenericTypes {$(
            $Variant($VariantType),
        )+}

        const _: () = {
            impl Type for $UnionOfNonGenericTypes {
                type NonGeneric = Self;
                type ValueMaybeFromInput = ValueOfNonGenericTypesMaybeFromInput;
                impl_type_for_non_generic! {fn}
                impl_type_for_sized! {}
            }

            impl TypeSized for $UnionOfNonGenericTypes {
                type NonGenericSized = Self;
                type ValueMaybeFromInputSized = ValueOfNonGenericTypesMaybeFromInput;
            }

            impl TypeNonGenericIntoTypeWithInto for $UnionOfNonGenericTypes {}

            impl TypeNonGeneric for $UnionOfNonGenericTypes {
                type ValueNotFromInput = ValueOfNonGenericTypesNotFromInput;
                fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$Variant(ty) => ty.type_non_generic_to_into_tokens().into_token_stream2(),
                    )+}
                }
                type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
            }

            impl TypeNonGenericSized for $UnionOfNonGenericTypes {
                type ValueNotFromInputSized = ValueOfNonGenericTypesNotFromInput;
            }

            #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
            $vis enum ValueOfNonGenericTypesMaybeFromInput {
                __FromInput(ValueFromInput<$UnionOfNonGenericTypes>),
                $(
                    $Variant(<$VariantType as TypeNonGeneric>::ValueNotFromInput),
                )+
            }

            impl Value for ValueOfNonGenericTypesMaybeFromInput {
                type Type = $UnionOfNonGenericTypes;
                fn ty(&self) -> Self::Type {
                    match self {
                        Self::__FromInput(val) => val.ty(),
                        $(
                        Self::$Variant(val) => $UnionOfNonGenericTypes::$Variant(val.ty()),
                        )+
                    }
                }

                fn arbitrary_value_of_type(
                    ty: &Self::Type,
                    u: &mut arbitrary::Unstructured<'_>,
                ) -> arbitrary::Result<Self> {
                    if u.arbitrary::<bool>()? {
                        return Ok(Self::__FromInput(ValueFromInput::new(*ty)));
                    }
                    ValueOfNonGenericTypesNotFromInput::arbitrary_value_of_type(ty, u)
                        .map(Into::into)
                }
                fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.value_to_serde(ctx).into_token_stream2(),
                        $(
                        Self::$Variant(val) => val.value_to_serde(ctx).into_token_stream2(),
                        )+
                    }
                }

                crate::values::impl_pointer_value_to_program! {'_}
            }

            impl ValueSized for ValueOfNonGenericTypesMaybeFromInput {
                type TypeSized = Self::Type;
                fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.value_to_program(ctx).into_token_stream2(),
                        $(
                        Self::$Variant(val) => val.value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
            }

            #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
            $vis enum ValueOfNonGenericTypesNotFromInput {$(
                $Variant(<$VariantType as TypeNonGeneric>::ValueNotFromInput),
            )+}

            impl Value for ValueOfNonGenericTypesNotFromInput {
                type Type = $UnionOfNonGenericTypes;
                fn ty(&self) -> Self::Type {
                    match self {$(
                        Self::$Variant(val) => $UnionOfNonGenericTypes::$Variant(val.ty()),
                    )+}
                }

                fn arbitrary_value_of_type(
                    ty: &Self::Type,
                    u: &mut arbitrary::Unstructured<'_>,
                ) -> arbitrary::Result<Self> {
                    match ty {$(
                        $UnionOfNonGenericTypes::$Variant(ty) => <_ as Value>::arbitrary_value_of_type(ty, u)
                            .map(Self::$Variant),
                    )+}
                }
                fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    self.value_to_program(ctx)
                }

                crate::values::impl_pointer_value_to_program! {'_}
            }

            impl ValueSized for ValueOfNonGenericTypesNotFromInput {
                type TypeSized = Self::Type;
                fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    self.value_not_from_input_to_into_tokens()
                }
            }

            impl ValueNotFromInput for ValueOfNonGenericTypesNotFromInput {
                type TypeNonGeneric = Self::Type;
                fn is_unreachable(&self) -> bool {
                    match self {$(
                        Self::$Variant(val) => val.is_unreachable(),
                    )+}
                }
                crate::values::impl_pointer_value_not_from_input_to_into_tokens! {}
            }

            impl ValueNotFromInputSized for ValueOfNonGenericTypesNotFromInput {
                type TypeNonGenericSized = Self::Type;
                fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$Variant(val) => val.value_not_from_input_to_into_tokens().into_token_stream2(),
                    )+}
                }
            }

            impl From<ValueOfNonGenericTypesNotFromInput> for ValueOfNonGenericTypesMaybeFromInput {
                fn from(v: ValueOfNonGenericTypesNotFromInput) -> Self {
                    match v {$(
                        ValueOfNonGenericTypesNotFromInput::$Variant(val) => Self::$Variant(val),
                    )+}
                }
            }
        };
    };
}

type TypeOfFinite<F> = <Finite<F> as Value>::Type;

define_union_of_non_generic_types!(
    pub(crate) enum FiniteFloat {
        F32(TypeOfFinite<f32>),
        F64(TypeOfFinite<f64>),
    }
);

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonNull;
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonFalse;
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonTrue;
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonEmptyArray;
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonEmptyObject;

impl_many!({
    {
        {
            use CJsonNull as SINGLETON;

            fn tokens() -> impl IntoTokens {
                quote!(::cjson::values::Null)
            }
        }
        {
            use CJsonFalse as SINGLETON;
            fn tokens() -> impl IntoTokens {
                quote!(::cjson::values::False)
            }
        }
        {
            use CJsonTrue as SINGLETON;
            fn tokens() -> impl IntoTokens {
                quote!(::cjson::values::True)
            }
        }
        {
            use CJsonEmptyArray as SINGLETON;
            fn tokens() -> impl IntoTokens {
                quote!(::cjson::values::EmptyArray)
            }
        }
        {
            use CJsonEmptyObject as SINGLETON;
            fn tokens() -> impl IntoTokens {
                quote!(::cjson::values::EmptyObject)
            }
        }
    }

    impl TypeNonGeneric for SINGLETON {
        type ValueNotFromInput = Self;
        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            tokens()
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl ValueNotFromInputSized for SINGLETON {
        type TypeNonGenericSized = Self;
        fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
            tokens()
        }
    }
});

/// `Length 1..=12`
#[derive(Debug, Clone)]
pub(crate) struct CJsonTuple<T>(Vec<T>);

impl CJsonTuple<()> {
    const LEN_RANGE: std::range::RangeInclusive<usize> =
        std::range::RangeInclusive { start: 1, last: 12 };
}

mod mutate_tuple;
mod tuple;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) enum JsonLiteral {
    Null(CJsonNull),
    False(CJsonFalse),
    True(CJsonTrue),
}

impl_many!({
    {
        {
            use CJsonNull as SINGLETON_TYPES;
        }
        {
            use CJsonTrue as SINGLETON_TYPES;
        }
        {
            use CJsonFalse as SINGLETON_TYPES;
        }
        {
            use JsonLiteral as SINGLETON_TYPES;
        }
        {
            use CJsonEmptyArray as SINGLETON_TYPES;
        }
        {
            use CJsonEmptyObject as SINGLETON_TYPES;
        }
    }

    impl Type for SINGLETON_TYPES {
        type NonGeneric = Self;
        type ValueMaybeFromInput = Self;

        impl_type_for_non_generic! {fn}
        impl_type_for_sized! {}
    }
    impl TypeSized for SINGLETON_TYPES {
        type NonGenericSized = Self;
        type ValueMaybeFromInputSized = Self;
    }

    impl TypeNonGenericIntoTypeWithInto for SINGLETON_TYPES {}

    impl TypeNonGenericSized for SINGLETON_TYPES {
        type ValueNotFromInputSized = Self;
    }
    impl SingletonTypes for SINGLETON_TYPES {
        type ValueOfSingletonTypes = Self;
    }

    impl Value for SINGLETON_TYPES {
        type Type = Self;

        fn ty(&self) -> Self::Type {
            *self
        }

        fn arbitrary_value_of_type(
            ty: &Self::Type,
            _: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            Ok(*ty)
        }

        fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
            self.value_to_program(ctx)
        }

        crate::values::impl_pointer_value_to_program! {'_}
    }

    impl ValueSized for SINGLETON_TYPES {
        type TypeSized = Self;
        fn value_to_program(&self, _: &mut ProgramContext) -> impl use<'_> + IntoTokens {
            self.value_not_from_input_to_into_tokens()
        }
    }

    impl ValueNotFromInput for SINGLETON_TYPES {
        type TypeNonGeneric = Self;
        fn is_unreachable(&self) -> bool {
            false
        }
        crate::values::impl_pointer_value_not_from_input_to_into_tokens! {}
    }
});

impl TypeNonGeneric for JsonLiteral {
    type ValueNotFromInput = Self;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        match self {
            JsonLiteral::Null(this) => this.type_non_generic_to_into_tokens().into_token_stream2(),
            JsonLiteral::False(this) => this.type_non_generic_to_into_tokens().into_token_stream2(),
            JsonLiteral::True(this) => this.type_non_generic_to_into_tokens().into_token_stream2(),
        }
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl ValueNotFromInputSized for JsonLiteral {
    type TypeNonGenericSized = Self;

    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        match self {
            JsonLiteral::Null(this) => this
                .value_not_from_input_to_into_tokens()
                .into_token_stream2(),
            JsonLiteral::False(this) => this
                .value_not_from_input_to_into_tokens()
                .into_token_stream2(),
            JsonLiteral::True(this) => this
                .value_not_from_input_to_into_tokens()
                .into_token_stream2(),
        }
    }
}

trait RawType {
    fn to_rust_code(&self) -> TokenStream;
}

macro_rules! impl_raw_types {
    ($($Ty:ident = $ty_suffixed:ident),+ $(,)?) => {$(
        impl RawType for $Ty {
            fn to_rust_code(&self) -> TokenStream {
                proc_macro2::Literal::$ty_suffixed(*self).into_token_stream2()
            }
        }
    )+};
}

impl_raw_types!(
    i8 = i8_suffixed,
    i16 = i16_suffixed,
    i32 = i32_suffixed,
    i64 = i64_suffixed,
    isize = isize_suffixed,
    i128 = i128_suffixed,
    u8 = u8_suffixed,
    u16 = u16_suffixed,
    u32 = u32_suffixed,
    u64 = u64_suffixed,
    usize = usize_suffixed,
    u128 = u128_suffixed,
);

impl RawType for f32 {
    fn to_rust_code(&self) -> TokenStream {
        match self.classify() {
            std::num::FpCategory::Nan => quote!(f32::NAN).into_token_stream2(),
            std::num::FpCategory::Infinite => {
                if self.is_sign_negative() {
                    quote!(f32::NEG_INFINITY).into_token_stream2()
                } else {
                    quote!(f32::INFINITY).into_token_stream2()
                }
            }
            _ => proc_macro2::Literal::f32_suffixed(*self).into_token_stream2(),
        }
    }
}

impl RawType for f64 {
    fn to_rust_code(&self) -> TokenStream {
        match self.classify() {
            std::num::FpCategory::Nan => quote!(f64::NAN).into_token_stream2(),
            std::num::FpCategory::Infinite => {
                if self.is_sign_negative() {
                    quote!(f64::NEG_INFINITY).into_token_stream2()
                } else {
                    quote!(f64::INFINITY).into_token_stream2()
                }
            }
            _ => proc_macro2::Literal::f64_suffixed(*self).into_token_stream2(),
        }
    }
}

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: TypeSized")]
pub(crate) struct TypeOfSlice<T: TypeSized>(T);

mod type_of_slice;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct TypeOfStr;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct TypeOfString;

pub(crate) type ImplTrait<T> = Boxed<<T as Trait>::Types>;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: Type")]
pub(crate) struct TypeOfBox<T: Type>(T);

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: Type")]
pub(crate) struct TypeOfRc<T: Type>(T);

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: Type")]
pub(crate) struct TypeOfArc<T: Type>(T);

mod pointer;

/// Array types whose LEN is not generic.
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: TypeSized")]
pub(crate) struct TypeOfArray<T: TypeSized>(T, impl_type_of_array::ArrayLen);

mod impl_type_of_array;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
#[arbitrary(bound = "T: TypeSized")]
pub(crate) struct TypeOfVec<T: TypeSized>(T);

mod type_of_vec;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonArrayOfIter<T>(T);

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonObjectOfIter<T>(T);

mod array_or_object_of_iter;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonChainArray<T>(T, T);
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonChainObject<T>(T, T);
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonChainString<T>(T, T);

mod chain;

/// Either of same set of types
#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonEither<T> {
    ty_a: T,
    ty_b: T,
}

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct ExternEither<T> {
    ty_a: T,
    ty_b: T,
}

mod either;

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct TypeOfOption<T>(pub T);

mod option;

type DynTokens = &'static dyn ToTokens;

trait WrapInnerType {
    fn wrap_inner_type(self, ty_inner: impl IntoTokens) -> impl IntoTokens;
}

/// Type path
impl WrapInnerType for DynTokens {
    fn wrap_inner_type(self, ty_inner: impl IntoTokens) -> impl IntoTokens {
        quote!(#self<#ty_inner>)
    }
}

struct RefInnerType;
impl WrapInnerType for RefInnerType {
    fn wrap_inner_type(self, ty_inner: impl IntoTokens) -> impl IntoTokens {
        quote!( &#ty_inner )
    }
}

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct Tuple<T>(pub T);

impl_many!({
    {
        {
            use TypeOfOption as WRAP_TYPE;
            use values::ValueOfOption as WRAP_VALUE;
            const WRAP_INNER_TYPE: DynTokens = &quote!(Option);

            use TypeNonGenericSized as TYPE_NON_GENERIC_BOUND;
            use TypeSized as TYPE_BOUND;
            use TypeSized as TYPE_SIZED_BOUND;
        }
        {
            use CJsonArrayOfIter as WRAP_TYPE;
            use CJsonArrayOfIter as WRAP_VALUE;
            const WRAP_INNER_TYPE: DynTokens = WRAP_TYPE::WRAP_INNER_TYPE;

            use TypeNonGenericSized as TYPE_NON_GENERIC_BOUND;
            use TypeSized as TYPE_BOUND;
            use TypeSized as TYPE_SIZED_BOUND;
        }
        {
            use CJsonObjectOfIter as WRAP_TYPE;
            use CJsonObjectOfIter as WRAP_VALUE;
            const WRAP_INNER_TYPE: DynTokens = WRAP_TYPE::WRAP_INNER_TYPE;

            use TypeNonGenericSized as TYPE_NON_GENERIC_BOUND;
            use TypeSized as TYPE_BOUND;
            use TypeSized as TYPE_SIZED_BOUND;
        }
    }

    impl<T: TYPE_BOUND> Type for WRAP_TYPE<T> {
        type NonGeneric = WRAP_TYPE<T::NonGeneric>;
        type ValueMaybeFromInput =
            values::ValueTopLevelMaybeFromInput<WRAP_VALUE<T::ValueMaybeFromInput>>;
        fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
            let ty_inner = self.0.type_to_program(ctx);
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }
        fn get_concrete_type_in<'a>(
            &'a self,
            cts: &'a crate::program::ConcreteTypes,
        ) -> std::borrow::Cow<'a, Self::NonGeneric> {
            std::borrow::Cow::Owned(WRAP_TYPE(self.0.get_concrete_type_in(cts).into_owned()))
        }
        impl_type_for_sized! {}
    }

    impl<T: TYPE_SIZED_BOUND> TypeSized for WRAP_TYPE<T> {
        type NonGenericSized = Self::NonGeneric;
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    }

    impl<TT: TYPE_BOUND> TypeNonGenericIntoType<WRAP_TYPE<TT>> for WRAP_TYPE<TT::NonGeneric> {
        fn type_non_generic_into_type(self) -> WRAP_TYPE<TT> {
            WRAP_TYPE(self.0.type_non_generic_into_type())
        }
    }

    impl<T: TYPE_NON_GENERIC_BOUND> TypeNonGeneric for WRAP_TYPE<T> {
        type ValueNotFromInput = WRAP_VALUE<T::ValueNotFromInput>;
        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let ty_inner = self.0.type_non_generic_to_into_tokens();
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl<T: TypeNonGenericSized> TypeNonGenericSized for WRAP_TYPE<T> {
        type ValueNotFromInputSized = Self::ValueNotFromInput;
    }
});
