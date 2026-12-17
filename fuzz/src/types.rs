use arbitrary::Arbitrary;
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    common_traits::CommonTraits,
    default_mutator::{
        DefaultMutateWithLimit, DefaultMutateWithNoLimit, GenerateWithLimit, GenerateWithNoLimit,
        MutateWithLimit, MutateWithNoLimit,
    },
    program::{GeneratingSampleInputs, ProgramContext},
    traits::Trait,
    utils::impl_many,
    value_from_input::ValueFromInput,
    values::{
        self, Finite, Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput,
        ValueNotFromInputSized, ValueNotFromInputSizedToProgram, ValueSized,
    },
};

macro_rules! assert_ty {
    ($ty:ty) => {
        $ty
    };
}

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
            _: crate::program::ProgramContext<'_, '_>,
        ) -> Self::TypeToProgram<'_> {
            self.type_non_generic_to_program()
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

pub(crate) enum GeneratedGenericType<'a, 'g, T> {
    BorrowedFromType(&'a T),
    BorrowedFromContext(&'g T),
    Owned(T),
}

impl<'a, 'g, T> From<T> for GeneratedGenericType<'a, 'g, T> {
    fn from(v: T) -> Self {
        Self::Owned(v)
    }
}

impl<'a, 'g, T> GeneratedGenericType<'a, 'g, T> {
    pub(crate) fn as_ref(&self) -> &T {
        match self {
            GeneratedGenericType::BorrowedFromType(this) => this,
            GeneratedGenericType::BorrowedFromContext(this) => this,
            GeneratedGenericType::Owned(this) => this,
        }
    }
    pub(crate) fn cast<R>(self) -> GeneratedGenericType<'a, 'g, R>
    where
        T: Into<R>,
        R: ::ref_cast::RefCast<From = T>,
    {
        self.cast_with(<R as ::ref_cast::RefCast>::ref_cast, Into::into)
    }
    pub(crate) fn cast_with<R>(
        self,
        map_ref: impl FnOnce(&T) -> &R,
        map: impl FnOnce(T) -> R,
    ) -> GeneratedGenericType<'a, 'g, R> {
        match self {
            GeneratedGenericType::BorrowedFromType(this) => {
                GeneratedGenericType::BorrowedFromType(map_ref(this))
            }
            GeneratedGenericType::BorrowedFromContext(this) => {
                GeneratedGenericType::BorrowedFromContext(map_ref(this))
            }
            GeneratedGenericType::Owned(this) => GeneratedGenericType::Owned(map(this)),
        }
    }
}

impl<'a, 'g, T: Clone> GeneratedGenericType<'a, 'g, T> {
    pub(crate) fn into_owned(self) -> T {
        let v = match self {
            GeneratedGenericType::BorrowedFromType(v) => v,
            GeneratedGenericType::BorrowedFromContext(v) => v,
            GeneratedGenericType::Owned(v) => return v,
        };
        v.clone()
    }
}

pub(crate) trait TypeInProgram {
    fn to_ty(&self) -> impl IntoTokens;

    type TypeNonGeneric: TypeNonGeneric;

    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>>;
}

impl<T: ?Sized + TypeInProgram> TypeInProgram for Box<T> {
    fn to_ty(&self) -> impl IntoTokens {
        T::to_ty(self)
    }

    type TypeNonGeneric = T::TypeNonGeneric;

    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        T::generate_sample_inputs(self, g)
    }
}

pub(crate) trait ErasedTypeInProgram {
    type ErasedTypeNonGeneric: TypeNonGeneric;
    fn erased_to_ty(&self) -> TokenStream;
    fn erased_generate_sample_inputs<'a, 'g>(
        &'a self,
        g: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::ErasedTypeNonGeneric>>;
}

impl<T: ?Sized + TypeInProgram> ErasedTypeInProgram for T {
    type ErasedTypeNonGeneric = T::TypeNonGeneric;

    fn erased_to_ty(&self) -> TokenStream {
        T::to_ty(self).into_token_stream2()
    }

    fn erased_generate_sample_inputs<'a, 'g>(
        &'a self,
        g: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::ErasedTypeNonGeneric>> {
        T::generate_sample_inputs(self, g)
    }
}

impl_many!({
    {
        {
            type TIP<'a, TNG> = dyn 'a + ErasedTypeInProgram<ErasedTypeNonGeneric = TNG>;
        }
    }

    impl<TNG: TypeNonGeneric> TypeInProgram for TIP<'_, TNG> {
        fn to_ty(&self) -> impl IntoTokens {
            Self::erased_to_ty(self)
        }

        type TypeNonGeneric = TNG;

        fn generate_sample_inputs<'a, 'g>(
            &'a self,
            g: GeneratingSampleInputs<'g>,
        ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
            Self::erased_generate_sample_inputs(self, g)
        }
    }
});

pub(crate) struct TypeNonGenericToProgram<
    'a,
    TY: TypeNonGeneric,
    TS: IntoTokens,
    F: Fn(&'a TY) -> TS,
>(pub &'a TY, pub F);

pub(crate) type TypeNonGenericToProgramFn<'a, TY, TS = TokenStream> =
    TypeNonGenericToProgram<'a, TY, TS, fn(&TY) -> TS>;

impl<'this, TY: TypeNonGeneric, TS: IntoTokens, F: Fn(&'this TY) -> TS> TypeInProgram
    for TypeNonGenericToProgram<'this, TY, TS, F>
{
    type TypeNonGeneric = TY;
    fn to_ty(&self) -> impl IntoTokens {
        (self.1)(self.0)
    }
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        _: GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        Ok(GeneratedGenericType::BorrowedFromType(self.0))
    }
}

#[derive(Debug, Clone, PartialEq, Arbitrary, ::borsh::BorshSerialize)]
pub(crate) struct Boxed<T>(pub std::boxed::Box<T>);

impl<T: borsh::BorshDeserialize> borsh::BorshDeserialize for Boxed<T> {
    fn deserialize_reader<R: std::io::prelude::Read>(reader: &mut R) -> std::io::Result<Self> {
        T::deserialize_reader(reader).map(Self::new)
    }
}

mod boxed;
mod boxed_mutate;

pub(crate) trait Type:
    CommonTraits
    + PartialEq
    + 'static
    + crate::default_mutator::DefaultMutateWithLimit
    + ::borsh::BorshSerialize
    + ::borsh::BorshDeserialize
{
    type ValueMaybeFromInput: Value<Type = Self>;
    type NonGeneric: TypeNonGeneric + TypeNonGenericIntoType<Self>;

    type TypeToProgram<'a>: TypeInProgram<TypeNonGeneric = Self::NonGeneric>
    where
        Self: 'a;
    fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_>;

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
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_>;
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
        #[derive(Debug, Clone, Copy, PartialEq, Arbitrary, ::mutatis::Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize,)]
        $vis enum $UnionOfRawTypes {$(
            $Variant,
        )+}

        impl crate::default_mutator::MutateWithNoLimit for <$UnionOfRawTypes as ::mutatis::DefaultMutate>::DefaultMutate {}
        impl crate::default_mutator::GenerateWithNoLimit for <$UnionOfRawTypes as ::mutatis::DefaultMutate>::DefaultMutate {}
        impl crate::default_mutator::DefaultMutateWithNoLimit for $UnionOfRawTypes {}

        const _: () = {
            impl Type for $UnionOfRawTypes {
                type TypeToProgram<'a> = TypeNonGenericToProgram<'a, Self, TokenStream, fn(&Self) -> TokenStream>;
                impl_type_for_non_generic! {}
                impl_type_for_sized! {}
            }

            impl TypeSized for $UnionOfRawTypes {
                type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
                type NonGenericSized = Self;
            }

            impl TypeNonGenericIntoTypeWithInto for $UnionOfRawTypes {}

            impl TypeNonGeneric for $UnionOfRawTypes {
                type ValueNotFromInput = ValueOfRawTypesNotFromInput;
                fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
                    TypeNonGenericToProgram(self, |v| {
                        match v {$(
                            Self::$Variant => quote! $variant_body.into_token_stream2(),
                        )+}
                    })
                }
                type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
            }

            impl TypeNonGenericSized for $UnionOfRawTypes {
                type ValueNotFromInputSized = ValueOfRawTypesNotFromInput;
            }

            #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
            $vis enum ValueOfRawTypesNotFromInput {$(
                $Variant $variant_body,
            )+}

            impl crate::default_mutator::MutateWithNoLimit for ValueOfRawTypesNotFromInputMutator {}
            impl crate::default_mutator::GenerateWithNoLimit for ValueOfRawTypesNotFromInputMutator {}
            impl crate::default_mutator::DefaultMutateWithNoLimit for ValueOfRawTypesNotFromInput {}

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

                fn generate_value_of_type(
                    ty: &Self::Type,
                    _: &mut crate::default_mutator::Limit,
                    cx: &mut ::mutatis::Context,
                ) -> ::mutatis::Result<Self> {
                    use mutatis::Generate as _;

                    match ty {$(
                        $UnionOfRawTypes::$Variant => <assert_ty!$variant_body as ::mutatis::DefaultMutate>::DefaultMutate::default().generate(cx)
                            .map(Self::$Variant),
                    )+}
                }

                fn mutate_without_mutating_type(
                    &mut self,
                    _: &mut crate::default_mutator::Limit,
                    mutations: &mut ::mutatis::Candidates<'_>,
                ) -> ::mutatis::Result<()> {
                    use mutatis::Mutate as _;

                    match self {$(
                        Self::$Variant(this) => <assert_ty!$variant_body as ::mutatis::DefaultMutate>::DefaultMutate::default().mutate(mutations, this),
                    )+}
                }

                crate::values::impl_pointer_value_to_program! {'_}
            }

            impl ValueSized for ValueOfRawTypesNotFromInput {
                type TypeSized = Self::Type;
                fn value_sized_to_program(&self, _: ProgramContext<'_, '_>) -> impl use<'_> + ValueInProgramSized {
                    self.value_not_from_input_sized_to_program()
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
                fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
                    let (ty, ts) = match self {$(
                        Self::$Variant(this) => (
                            quote! $variant_body.into_token_stream2(),
                            this.to_rust_code(),
                        ),
                    )+};
                    crate::values::ValueNotFromInputSizedToProgram::new(ty, ts)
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
        #[derive(Debug, Clone, Copy, PartialEq, Arbitrary, ::mutatis::Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
        $vis enum $UnionOfNonGenericTypes {$(
            $Variant($VariantType),
        )+}

        impl crate::default_mutator::MutateWithNoLimit for <$UnionOfNonGenericTypes as ::mutatis::DefaultMutate>::DefaultMutate {}
        impl crate::default_mutator::GenerateWithNoLimit for <$UnionOfNonGenericTypes as ::mutatis::DefaultMutate>::DefaultMutate {}
        impl crate::default_mutator::DefaultMutateWithNoLimit for $UnionOfNonGenericTypes {}

        const _: () = {
            impl Type for $UnionOfNonGenericTypes {
                type TypeToProgram<'a> = TypeNonGenericToProgram<'a, Self, TokenStream, fn(&Self) -> TokenStream>;
                impl_type_for_non_generic! {}
                impl_type_for_sized! {}
            }

            impl TypeSized for $UnionOfNonGenericTypes {
                type NonGenericSized = Self;
                type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
            }

            impl TypeNonGenericIntoTypeWithInto for $UnionOfNonGenericTypes {}

            impl TypeNonGeneric for $UnionOfNonGenericTypes {
                type ValueNotFromInput = ValueOfNonGenericTypesNotFromInput;
                fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
                    TypeNonGenericToProgram(self, |v| {
                        match v {$(
                            Self::$Variant(ty) => ty.type_non_generic_to_program().to_ty().into_token_stream2(),
                        )+}
                    })
                }
                type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
            }

            impl TypeNonGenericSized for $UnionOfNonGenericTypes {
                type ValueNotFromInputSized = ValueOfNonGenericTypesNotFromInput;
            }

            #[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
            $vis enum ValueOfNonGenericTypesNotFromInput {$(
                $Variant(<$VariantType as TypeNonGeneric>::ValueNotFromInput),
            )+}

            impl crate::default_mutator::MutateWithNoLimit for ValueOfNonGenericTypesNotFromInputMutator {}
            impl crate::default_mutator::GenerateWithNoLimit for ValueOfNonGenericTypesNotFromInputMutator {}
            impl crate::default_mutator::DefaultMutateWithNoLimit for ValueOfNonGenericTypesNotFromInput {}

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

                fn generate_value_of_type(
                    ty: &Self::Type,
                    limit: &mut crate::default_mutator::Limit,
                    cx: &mut ::mutatis::Context,
                ) -> ::mutatis::Result<Self> {
                    match ty {$(
                        $UnionOfNonGenericTypes::$Variant(ty) => <_ as Value>::generate_value_of_type(ty, limit, cx)
                            .map(Self::$Variant),
                    )+}
                }

                fn mutate_without_mutating_type(
                    &mut self,
                    limit: &mut crate::default_mutator::Limit,
                    mutations: &mut ::mutatis::Candidates<'_>,
                ) -> ::mutatis::Result<()> {
                    match self {$(
                        Self::$Variant(this) => this.mutate_without_mutating_type(limit, mutations),
                    )+}
                }

                crate::values::impl_pointer_value_to_program! {'_}
            }

            impl ValueSized for ValueOfNonGenericTypesNotFromInput {
                type TypeSized = Self::Type;
                fn value_sized_to_program(&self, _: ProgramContext<'_, '_>) -> impl use<'_> + ValueInProgramSized {
                    self.value_not_from_input_sized_to_program()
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
                fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
                    let (ty, expr, serde) = match self {$(
                        Self::$Variant(val) => {
                            let val = val.value_not_from_input_sized_to_program();
                            (
                                val.ty().into_token_stream2(),
                                val.to_expr().into_token_stream2(),
                                val.to_serde_expr().into_token_stream2(),
                            )
                        },
                    )+};
                    crate::values::ValueNotFromInputSizedToProgram {
                        ty,
                        expr,
                        serde,
                    }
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

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonNull;
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonFalse;
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonTrue;
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonEmptyArray;
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonEmptyObject;

impl_many!({
    {
        {
            use CJsonNull as SINGLETON;

            fn tokens() -> impl IntoTokens + ToTokens {
                quote!(::cjson::values::Null)
            }
        }
        {
            use CJsonFalse as SINGLETON;
            fn tokens() -> impl IntoTokens + ToTokens {
                quote!(::cjson::values::False)
            }
        }
        {
            use CJsonTrue as SINGLETON;
            fn tokens() -> impl IntoTokens + ToTokens {
                quote!(::cjson::values::True)
            }
        }
        {
            use CJsonEmptyArray as SINGLETON;
            fn tokens() -> impl IntoTokens + ToTokens {
                quote!(::cjson::values::EmptyArray)
            }
        }
        {
            use CJsonEmptyObject as SINGLETON;
            fn tokens() -> impl IntoTokens + ToTokens {
                quote!(::cjson::values::EmptyObject)
            }
        }
    }

    impl TypeNonGeneric for SINGLETON {
        type ValueNotFromInput = Self;
        fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
            TypeNonGenericToProgram(self, |_| tokens().into_token_stream2())
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl ValueNotFromInputSized for SINGLETON {
        type TypeNonGenericSized = Self;
        fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
            ValueNotFromInputSizedToProgram::new(tokens(), tokens())
        }
    }
});

// TODO: deserialize with validation
/// `Length 1..=12`
#[derive(Debug, Clone, PartialEq, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct CJsonTuple<T>(Vec<T>);

impl CJsonTuple<()> {
    const LEN_RANGE: std::range::RangeInclusive<usize> =
        std::range::RangeInclusive { start: 1, last: 12 };
}

mod mutate_tuple;
mod tuple;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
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

    impl crate::default_mutator::MutateWithNoLimit
        for <SINGLETON_TYPES as ::mutatis::DefaultMutate>::DefaultMutate
    {
    }
    impl crate::default_mutator::GenerateWithNoLimit
        for <SINGLETON_TYPES as ::mutatis::DefaultMutate>::DefaultMutate
    {
    }
    impl crate::default_mutator::DefaultMutateWithNoLimit for SINGLETON_TYPES {}

    impl Type for SINGLETON_TYPES {
        type NonGeneric = Self;
        type ValueMaybeFromInput = Self;

        type TypeToProgram<'a> =
            TypeNonGenericToProgram<'a, Self, TokenStream, fn(&Self) -> TokenStream>;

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

        fn generate_value_of_type(
            ty: &Self::Type,
            _: &mut crate::default_mutator::Limit,
            _: &mut mutatis::Context,
        ) -> mutatis::Result<Self> {
            Ok(*ty)
        }

        fn mutate_without_mutating_type(
            &mut self,
            _: &mut crate::default_mutator::Limit,
            _: &mut mutatis::Candidates<'_>,
        ) -> mutatis::Result<()> {
            Ok(())
        }

        crate::values::impl_pointer_value_to_program! {'_}
    }

    impl ValueSized for SINGLETON_TYPES {
        type TypeSized = Self;
        fn value_sized_to_program(
            &self,
            _: ProgramContext<'_, '_>,
        ) -> impl use<'_> + ValueInProgramSized {
            self.value_not_from_input_sized_to_program()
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

    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        TypeNonGenericToProgram(self, |v| match v {
            JsonLiteral::Null(this) => this
                .type_non_generic_to_program()
                .to_ty()
                .into_token_stream2(),
            JsonLiteral::False(this) => this
                .type_non_generic_to_program()
                .to_ty()
                .into_token_stream2(),
            JsonLiteral::True(this) => this
                .type_non_generic_to_program()
                .to_ty()
                .into_token_stream2(),
        })
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl ValueNotFromInputSized for JsonLiteral {
    type TypeNonGenericSized = Self;

    fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
        let (ty, expr) = match self {
            JsonLiteral::Null(this) => {
                let this = this.value_not_from_input_sized_to_program();
                (
                    this.ty().into_token_stream2(),
                    this.to_expr().into_token_stream2(),
                )
            }
            JsonLiteral::False(this) => {
                let this = this.value_not_from_input_sized_to_program();
                (
                    this.ty().into_token_stream2(),
                    this.to_expr().into_token_stream2(),
                )
            }
            JsonLiteral::True(this) => {
                let this = this.value_not_from_input_sized_to_program();
                (
                    this.ty().into_token_stream2(),
                    this.to_expr().into_token_stream2(),
                )
            }
        };
        ValueNotFromInputSizedToProgram::new(ty, expr)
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

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::ref_cast::RefCast,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[repr(transparent)]
pub(crate) struct TypeOfSlice<T>(T);

impl<T: TypeSized> From<T> for TypeOfSlice<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

mod type_of_slice;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct TypeOfStr;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct TypeOfString;

// TODO: should we rename this to TypeOfRefWithElidedLifetime<T> ?
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct TypeOfRef<T>(pub T);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct TypeOfBox<T>(T);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct TypeOfRc<T>(T);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct TypeOfArc<T>(T);

mod pointer;

/// Array types whose LEN is not generic.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "T: TypeSized")]
pub(crate) struct TypeOfArray<T: TypeSized>(T, array::ArrayLen);

mod array;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct TypeOfVec<T>(T);

impl<T: TypeSized> From<T> for TypeOfVec<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

mod type_of_vec;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::ref_cast::RefCast,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[repr(transparent)]
pub(crate) struct CJsonArrayOfIter<T>(T);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::ref_cast::RefCast,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[repr(transparent)]
pub(crate) struct CJsonObjectOfIter<T>(T);

mod array_or_object_of_iter;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonChainArray<T>(T, T);
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonChainObject<T>(T, T);
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonChainString<T>(T, T);

mod chain;

/// Either of same set of types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct CJsonEither<T> {
    ty_a: T,
    ty_b: T,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct ExternEither<T> {
    ty_a: T,
    ty_b: T,
}

mod either;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
    ::ref_cast::RefCast,
)]
#[repr(transparent)]
pub(crate) struct TypeOfOption<T>(pub T);

pub(crate) type DynTokens = &'static dyn ToTokens;

pub(crate) trait WrapInnerType {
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

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct Tuple<T>(pub T);

impl_many!({
    {
        {
            use TypeOfOption as WRAP_TYPE;
            use values::ValueOfOption as WRAP_VALUE;

            use TypeNonGenericSized as TYPE_NON_GENERIC_BOUND;
            use TypeSized as TYPE_BOUND;
            use TypeSized as TYPE_SIZED_BOUND;
        }
        {
            use CJsonArrayOfIter as WRAP_TYPE;
            use CJsonArrayOfIter as WRAP_VALUE;

            use TypeNonGenericSized as TYPE_NON_GENERIC_BOUND;
            use TypeSized as TYPE_BOUND;
            use TypeSized as TYPE_SIZED_BOUND;
        }
        {
            use CJsonObjectOfIter as WRAP_TYPE;
            use CJsonObjectOfIter as WRAP_VALUE;

            use TypeNonGenericSized as TYPE_NON_GENERIC_BOUND;
            use TypeSized as TYPE_BOUND;
            use TypeSized as TYPE_SIZED_BOUND;
        }
    }

    const WRAP_INNER_TYPE: DynTokens = WRAP_TYPE::WRAP_INNER_TYPE;

    pub(crate) struct WrapTypeToProgram<T>(T);

    impl<T: TypeInProgram<TypeNonGeneric: TypeNonGenericSized>> TypeInProgram for WrapTypeToProgram<T> {
        type TypeNonGeneric = WRAP_TYPE<T::TypeNonGeneric>;
        fn to_ty(&self) -> impl IntoTokens {
            let ty_inner = self.0.to_ty();
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }
        fn generate_sample_inputs<'a, 'g>(
            &'a self,
            g: GeneratingSampleInputs<'g>,
        ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
            self.0.generate_sample_inputs(g).map(|v| {
                v.cast_with(
                    <Self::TypeNonGeneric as ::ref_cast::RefCast>::ref_cast,
                    WRAP_TYPE,
                )
            })
        }
    }

    impl<T: TYPE_BOUND> Type for WRAP_TYPE<T> {
        type NonGeneric = WRAP_TYPE<T::NonGeneric>;
        type ValueMaybeFromInput =
            values::ValueTopLevelMaybeFromInput<WRAP_VALUE<T::ValueMaybeFromInput>>;

        type TypeToProgram<'a>
            = WrapTypeToProgram<T::TypeToProgram<'a>>
        where
            Self: 'a;
        fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
            let ty_inner = self.0.type_to_program(ctx);
            WrapTypeToProgram(ty_inner)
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
        fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
            let ty_inner = self.0.type_non_generic_to_program();
            WrapTypeToProgram(ty_inner)
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl<T: TypeNonGenericSized> TypeNonGenericSized for WRAP_TYPE<T> {
        type ValueNotFromInputSized = Self::ValueNotFromInput;
    }
});

impl_many!({
    {
        {
            use TypeOfRef as VALUE;
        }
        {
            use TypeOfBox as VALUE;
        }
        {
            use TypeOfRc as VALUE;
        }
        {
            use TypeOfArc as VALUE;
        }
        {
            use TypeOfOption as VALUE;
        }
        {
            use CJsonArrayOfIter as VALUE;
        }
        {
            use CJsonObjectOfIter as VALUE;
        }
        {
            use Tuple as VALUE;
        }
        {
            use TypeOfSlice as VALUE;
        }
        {
            use TypeOfVec as VALUE;
        }
        {
            use crate::never_type::NeverType as VALUE;
        }
        {
            use crate::never_type::PanicAsNever as VALUE;
        }
    }

    #[derive(Default)]
    pub(crate) struct Mutator<T>(T);

    impl<M: MutateWithLimit<V>, V> MutateWithLimit<VALUE<V>> for Mutator<M> {
        fn mutate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut VALUE<V>,
        ) -> mutatis::Result<()> {
            self.0.mutate_with_limit(limit, mutations, &mut value.0)
        }
        fn mutation_count_with_limit(
            &self,
            limit: &crate::default_mutator::Limit,
            value: &VALUE<V>,
            shrink: bool,
        ) -> Option<u32> {
            self.0.mutation_count_with_limit(limit, &value.0, shrink)
        }
    }
    impl<M: GenerateWithLimit<V>, V> GenerateWithLimit<VALUE<V>> for Mutator<M> {
        fn generate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            context: &mut mutatis::Context,
        ) -> mutatis::Result<VALUE<V>> {
            self.0.generate_with_limit(limit, context).map(VALUE)
        }
    }
    impl<V: DefaultMutateWithLimit> DefaultMutateWithLimit for VALUE<V> {
        type DefaultMutateWithLimit = Mutator<V::DefaultMutateWithLimit>;
    }
});

impl_many!({
    {
        {
            use TypeOfStr as TYPE;
        }
        {
            use TypeOfString as TYPE;
        }
    }

    impl MutateWithNoLimit for <TYPE as ::mutatis::DefaultMutate>::DefaultMutate {}
    impl GenerateWithNoLimit for <TYPE as ::mutatis::DefaultMutate>::DefaultMutate {}
    impl DefaultMutateWithNoLimit for TYPE {}
});
