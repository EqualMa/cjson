use core::fmt;

use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    generic_type::{GenericType, InputTypesOfGeneric},
    never_type::{DefineNeverType, NeverType},
    program::ProgramContext,
    types::{
        CJsonArrayOfIter, CJsonChainArray, CJsonChainObject, CJsonChainString, CJsonEither,
        CJsonEmptyArray, CJsonEmptyObject, CJsonObjectOfIter, CJsonTuple, ExternEither,
        FiniteFloat, Float, ImplTrait, Int, JsonLiteral, Tuple, Type, TypeNonGeneric,
        TypeNonGenericIntoType, TypeNonGenericSized, TypeOfArc, TypeOfArray, TypeOfBox,
        TypeOfOption, TypeOfRc, TypeOfRef, TypeOfSlice, TypeOfStr, TypeOfString, TypeOfVec,
        TypeSized,
    },
    value_from_input::{
        ValueFromInputOfTrait, ValueFromInputOfTraitInputTypes, ValueFromInputOfTraitMaybeSized,
    },
    values::{Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

pub(crate) trait Trait: 'static + fmt::Debug + Clone + Copy {
    type Types: Type;

    fn trait_bounds() -> impl IntoTokens;

    type TraitSized: TraitSized;
}

pub(crate) trait TraitSized: Trait<Types = Self::TypesSized, TraitSized = Self> {
    type TypesSized: TypeSized;
}

#[derive(Debug, Clone, Copy, Arbitrary, ::mutatis::Mutate)]
pub(crate) struct CJsonNever;

impl DefineNeverType for CJsonNever {
    fn paren_panic_args(&self) -> impl IntoTokens {
        quote! { ("initiating ::cjson::values::Never") }
    }

    fn ty(&self) -> impl IntoTokens {
        quote!(::cjson::values::Never)
    }
}

macro_rules! expand_ty_or {
    [[]         $or:ty] => [$or];
    [[$pred:ty] $or:ty] => [$pred];
}

macro_rules! expand_if_not {
    [[]            $($expand:tt)*] => [$($expand)*];
    [[$($not:tt)+] $($expand:tt)*] => [];
}

macro_rules! expand_if_else {
    [[]             {$($if:tt)*} {$($else:tt)*}] => [$($else)*];
    [[$($pred:tt)+] {$($if:tt)*} {$($else:tt)*}] => [$($if)*];
}

macro_rules! define {
    ({
        #[trait_bounds $paren_trait_bounds:tt]
        $(#[trait_sized($TraitNameForSized:ty)])?
        $(#[trait_maybe_sized($TraitNameForMaybeSized:ident)])?
        $vis:vis enum $TraitName:ident {$(
            // $(#$trait_variant_attr:tt)*
            $TraitVariant:ident($VariantType:ty)
        ),+ $(,)?}
    }) => {
        #[derive(Debug, Clone, Copy)]
        $vis enum $TraitName {}

        const _: () = {
            impl Trait for $TraitName {
                type Types = TraitTypes;
                fn trait_bounds() -> impl IntoTokens {
                    ::typed_quote::quote! $paren_trait_bounds
                }
                type TraitSized = expand_ty_or![[$($TraitNameForSized)?] Self];
            }

            #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
            #[mutatis(default_mutate = false)]
            $vis enum TraitTypes {
                __Generic(GenericType<$TraitName>),
                $(
                $TraitVariant($VariantType),
                )+
            }

            #[derive(Default)]
            $vis struct TraitTypesMutatorDefault(Box<TraitTypesMutator<
                <GenericType<$TraitName> as ::mutatis::DefaultMutate>::DefaultMutate,
                $(
                <$VariantType as ::mutatis::DefaultMutate>::DefaultMutate,
                )+
            >>);

            crate::utils::wrap_mutator! {
                |self: TraitTypesMutatorDefault| self.0,
                ValueType![TraitTypes],
                |value| value,
                |value| value,
                ::core::convert::identity,
            }

            impl ::mutatis::DefaultMutate for TraitTypes {
                type DefaultMutate = TraitTypesMutatorDefault;
            }

            impl Type for TraitTypes {
                type ValueMaybeFromInput = ValueMaybeFromInputOfTraitTypes;
                type NonGeneric = TraitTypesNonGeneric;
                fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__Generic(ty) => ty.to_program(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(ty) => ty.type_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn get_concrete_type_in<'a>(&'a self, cts: &'a crate::program::ConcreteTypes) -> ::std::borrow::Cow<'a, Self::NonGeneric> {
                    match self {
                        Self::__Generic(ty) => ::std::borrow::Cow::Borrowed(ty.get_concrete_type_in(cts)),
                        $(
                        Self::$TraitVariant(ty) => ::std::borrow::Cow::Owned(TraitTypesNonGeneric::$TraitVariant(ty.get_concrete_type_in(cts).into_owned())),
                        )+
                    }
                }

                expand_if_else! { [$($TraitNameForSized)?] {
                    type TopLevelInputType = TraitInputTypes;
                    fn type_from_top_level_input(ty: &Self::TopLevelInputType) -> Self {
                        match ty {
                            TraitInputTypes::__Generic(ty) => TraitTypes::__Generic(ty.to_non_input_generic_type()),
                            $(
                            TraitInputTypes::$TraitVariant(ty) => TraitTypes::$TraitVariant(
                                <$VariantType as Type>::type_from_top_level_input(
                                    ty
                                )
                            ),
                            )+
                        }
                    }
                    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
                        match self {
                            TraitTypes::__Generic(ty) => TraitInputTypes::__Generic(ty.to_input_types()),
                            $(
                            TraitTypes::$TraitVariant(ty) => TraitInputTypes::$TraitVariant(
                                <$VariantType as Type>::type_into_top_level_input(
                                    ty
                                )
                            ),
                            )+
                        }
                    }
                } {
                    // $TraitName is Sized
                    crate::types::impl_type_for_sized! {}
                }}
            }

            #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
            #[mutatis(default_mutate = false)]
            $vis enum TraitTypesNonGeneric {
                $(
                $TraitVariant(<$VariantType as Type>::NonGeneric),
                )+
            }

            #[derive(Default)]
            $vis struct TraitTypesNonGenericMutatorDefault(Box<TraitTypesNonGenericMutator<
                $(
                <<$VariantType as Type>::NonGeneric as ::mutatis::DefaultMutate>::DefaultMutate,
                )+
            >>);

            crate::utils::wrap_mutator! {
                |self: TraitTypesNonGenericMutatorDefault| self.0,
                ValueType![TraitTypesNonGeneric],
                |value| value,
                |value| value,
                ::core::convert::identity,
            }

            impl ::mutatis::DefaultMutate for TraitTypesNonGeneric {
                type DefaultMutate = TraitTypesNonGenericMutatorDefault;
            }

            impl Type for TraitTypesNonGeneric {
                crate::types::impl_type_for_non_generic! {}
                expand_if_else! { [$($TraitNameForSized)?] {
                    type TopLevelInputType = TraitInputTypesNonGeneric;
                    fn type_from_top_level_input(ty: &Self::TopLevelInputType) -> Self {
                        match ty {
                            $(
                            TraitInputTypesNonGeneric::$TraitVariant(ty) => Self::$TraitVariant(
                                <<$VariantType as Type>::NonGeneric as Type>::type_from_top_level_input(ty)
                            ),
                            )+
                        }
                    }
                    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
                        match self {
                            $(
                            Self::$TraitVariant(ty) => TraitInputTypesNonGeneric::$TraitVariant(
                                <<$VariantType as Type>::NonGeneric as Type>::type_into_top_level_input(ty)
                            ),
                            )+
                        }
                    }
                } {
                    // $TraitName is Sized
                    crate::types::impl_type_for_sized! {}
                }}

            }

            impl TypeNonGeneric for TraitTypesNonGeneric {
                type ValueNotFromInput = ValueNotFromInputOfTraitTypesNonGeneric;
                fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
                    match self {
                        $(
                        Self::$TraitVariant(ty) => ty.type_non_generic_to_into_tokens().into_token_stream2(),
                        )+
                    }
                }
                type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
            }

            impl TypeNonGenericIntoType<TraitTypes> for TraitTypesNonGeneric {
                fn type_non_generic_into_type(self) -> TraitTypes {
                    match self {
                        $(
                        Self::$TraitVariant(ty) => TraitTypes::$TraitVariant(ty.type_non_generic_into_type()),
                        )+
                    }
                }
            }

            impl TypeNonGenericIntoType<TraitTypesNonGeneric> for TraitTypesNonGeneric {
                fn type_non_generic_into_type(self) -> TraitTypesNonGeneric {
                    self
                }
            }

            #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
            #[mutatis(default_mutate = false)]
            $vis enum ValueMaybeFromInputOfTraitTypes {
                __FromInput(
                    expand_if_else! {
                        [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                        {ValueFromInputOfTraitMaybeSized<$TraitName>}
                        {ValueFromInputOfTrait<$TraitName>}
                    }
                ),
                // $($VariantNever(ValueFromInput<>),)?
                $(
                $TraitVariant(<$VariantType as Type>::ValueMaybeFromInput),
                )+
            }

            #[derive(Default)]
            $vis struct ValueMaybeFromInputOfTraitTypesMutatorDefault(Box<
                ValueMaybeFromInputOfTraitTypesMutator<
                    <expand_if_else! {
                        [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                        {ValueFromInputOfTraitMaybeSized<$TraitName>}
                        {ValueFromInputOfTrait<$TraitName>}
                    } as ::mutatis::DefaultMutate>::DefaultMutate,
                    $(
                    <<$VariantType as Type>::ValueMaybeFromInput as ::mutatis::DefaultMutate>::DefaultMutate,
                    )+
                >
            >);

            crate::utils::wrap_mutator! {
                |self: ValueMaybeFromInputOfTraitTypesMutatorDefault| self.0,
                ValueType![ValueMaybeFromInputOfTraitTypes],
                |value| value,
                |value| value,
                ::core::convert::identity,
            }

            impl ::mutatis::DefaultMutate for ValueMaybeFromInputOfTraitTypes {
                type DefaultMutate = ValueMaybeFromInputOfTraitTypesMutatorDefault;
            }

            expand_if_else! { [$($TraitNameForSized)?] {
                // $TraitName might not be Sized
                #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
                #[mutatis(default_mutate = false)]
                $vis enum TraitInputTypes {
                    __Generic(InputTypesOfGeneric<$TraitName>),
                    $(
                    $TraitVariant(<$VariantType as Type>::TopLevelInputType),
                    )+
                }

                #[derive(Default)]
                $vis struct TraitInputTypesMutatorDefault(Box<TraitInputTypesMutator<
                    <InputTypesOfGeneric<$TraitName> as ::mutatis::DefaultMutate>::DefaultMutate,
                    $(
                    <<$VariantType as Type>::TopLevelInputType as ::mutatis::DefaultMutate>::DefaultMutate,
                    )+
                >>);

                crate::utils::wrap_mutator! {
                    |self: TraitInputTypesMutatorDefault| self.0,
                    ValueType![TraitInputTypes],
                    |value| value,
                    |value| value,
                    ::core::convert::identity,
                }

                impl ::mutatis::DefaultMutate for TraitInputTypes {
                    type DefaultMutate = TraitInputTypesMutatorDefault;
                }

                #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
                #[mutatis(default_mutate = false)]
                $vis enum TraitInputTypesNonGeneric {
                    $(
                    $TraitVariant(
                        <
                            <$VariantType as Type>::TopLevelInputType
                            as TypeSized
                        >::NonGenericSized
                    ),
                    )+
                }

                #[derive(Default)]
                $vis struct TraitInputTypesNonGenericMutatorDefault(Box<TraitInputTypesNonGenericMutator<
                    $(
                    <<
                        <$VariantType as Type>::TopLevelInputType
                        as TypeSized
                    >::NonGenericSized as ::mutatis::DefaultMutate>::DefaultMutate,
                    )+
                >>);

                crate::utils::wrap_mutator! {
                    |self: TraitInputTypesNonGenericMutatorDefault| self.0,
                    ValueType![TraitInputTypesNonGeneric],
                    |value| value,
                    |value| value,
                    ::core::convert::identity,
                }

                impl ::mutatis::DefaultMutate for TraitInputTypesNonGeneric {
                    type DefaultMutate = TraitInputTypesNonGenericMutatorDefault;
                }

                #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
                #[mutatis(default_mutate = false)]
                $vis enum ValueMaybeFromInputOfTraitInputTypes {
                    __FromInput(ValueFromInputOfTraitInputTypes<$TraitName>),
                    // $($VariantNever(ValueFromInput<>),)?
                    $(
                    $TraitVariant(
                        <
                            <$VariantType as Type>::TopLevelInputType
                            as TypeSized
                        >::ValueMaybeFromInputSized
                    ),
                    )+
                }

                #[derive(Default)]
                $vis struct ValueMaybeFromInputOfTraitInputTypesMutatorDefault(Box<ValueMaybeFromInputOfTraitInputTypesMutator<
                    <ValueFromInputOfTraitInputTypes<$TraitName> as ::mutatis::DefaultMutate>::DefaultMutate,
                    $(
                    <<
                        <$VariantType as Type>::TopLevelInputType
                        as TypeSized
                    >::ValueMaybeFromInputSized as ::mutatis::DefaultMutate>::DefaultMutate,
                    )+
                >>);

                crate::utils::wrap_mutator! {
                    |self: ValueMaybeFromInputOfTraitInputTypesMutatorDefault| self.0,
                    ValueType![ValueMaybeFromInputOfTraitInputTypes],
                    |value| value,
                    |value| value,
                    ::core::convert::identity,
                }

                impl ::mutatis::DefaultMutate for ValueMaybeFromInputOfTraitInputTypes {
                    type DefaultMutate = ValueMaybeFromInputOfTraitInputTypesMutatorDefault;
                }

                #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
                #[mutatis(default_mutate = false)]
                $vis enum ValueNotFromInputOfTraitInputTypesNonGeneric {$(
                    $TraitVariant(
                        <<
                            <$VariantType as Type>::TopLevelInputType
                            as TypeSized
                        >::NonGenericSized as TypeNonGenericSized>::ValueNotFromInputSized
                    ),
                )+}

                #[derive(Default)]
                $vis struct ValueNotFromInputOfTraitInputTypesNonGenericMutatorDefault(Box<ValueNotFromInputOfTraitInputTypesNonGenericMutator<
                    $(
                    <<<
                        <$VariantType as Type>::TopLevelInputType
                        as TypeSized
                    >::NonGenericSized as TypeNonGenericSized>::ValueNotFromInputSized as ::mutatis::DefaultMutate>::DefaultMutate,
                    )+
                >>);

                crate::utils::wrap_mutator! {
                    |self: ValueNotFromInputOfTraitInputTypesNonGenericMutatorDefault| self.0,
                    ValueType![ValueNotFromInputOfTraitInputTypesNonGeneric],
                    |value| value,
                    |value| value,
                    ::core::convert::identity,
                }

                impl ::mutatis::DefaultMutate for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type DefaultMutate = ValueNotFromInputOfTraitInputTypesNonGenericMutatorDefault;
                }

                impl Type for TraitInputTypes {
                    type ValueMaybeFromInput = ValueMaybeFromInputOfTraitInputTypes;
                    type NonGeneric = TraitInputTypesNonGeneric;
                    fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {
                            Self::__Generic(ty) => ty.to_program(ctx).into_token_stream2(),
                            $(
                            Self::$TraitVariant(ty) => ty.type_to_program(ctx).into_token_stream2(),
                            )+
                        }
                    }
                    fn get_concrete_type_in<'a>(&'a self, cts: &'a crate::program::ConcreteTypes) -> ::std::borrow::Cow<'a, Self::NonGeneric> {
                        match self {
                            Self::__Generic(ty) => ::std::borrow::Cow::Owned(ty.get_concrete_type_in(cts)),
                            $(
                            Self::$TraitVariant(ty) => ::std::borrow::Cow::Owned(TraitInputTypesNonGeneric::$TraitVariant(ty.get_concrete_type_in(cts).into_owned())),
                            )+
                        }
                    }
                    crate::types::impl_type_for_sized! {}
                }

                impl TypeSized for TraitInputTypes {
                    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
                    type NonGenericSized = Self::NonGeneric;
                }

                impl Type for TraitInputTypesNonGeneric {
                    crate::types::impl_type_for_non_generic! {}
                    crate::types::impl_type_for_sized! {}
                }
                impl TypeSized for TraitInputTypesNonGeneric {
                    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
                    type NonGenericSized = Self::NonGeneric;
                }

                impl TypeNonGeneric for TraitInputTypesNonGeneric {
                    type ValueNotFromInput = ValueNotFromInputOfTraitInputTypesNonGeneric;
                    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
                        match self {
                            $(
                            Self::$TraitVariant(ty) => ty.type_non_generic_to_into_tokens().into_token_stream2(),
                            )+
                        }
                    }
                    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
                }
                impl TypeNonGenericSized for TraitInputTypesNonGeneric {
                    type ValueNotFromInputSized = Self::ValueNotFromInput;
                }

                impl TypeNonGenericIntoType<TraitInputTypes> for TraitInputTypesNonGeneric {
                    fn type_non_generic_into_type(self) -> TraitInputTypes {
                        match self {
                            $(
                            Self::$TraitVariant(ty) => TraitInputTypes::$TraitVariant(ty.type_non_generic_into_type()),
                            )+
                        }
                    }
                }
                impl TypeNonGenericIntoType<TraitInputTypesNonGeneric> for TraitInputTypesNonGeneric {
                    fn type_non_generic_into_type(self) -> TraitInputTypesNonGeneric {
                        self
                    }
                }

                impl Value for ValueMaybeFromInputOfTraitInputTypes {
                    type Type = TraitInputTypes;
                    fn ty(&self) -> Self::Type {
                        match self {
                            Self::__FromInput(val) => TraitInputTypes::__Generic(val.ty().clone()),
                            $(
                            Self::$TraitVariant(val) => TraitInputTypes::$TraitVariant(val.ty()),
                            )+
                        }
                    }

                    fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                        match ty {
                            TraitInputTypes::__Generic(ty) => Ok(Self::__FromInput(
                                ValueFromInputOfTraitInputTypes::new(ty.clone())
                            )),
                            $(
                            TraitInputTypes::$TraitVariant(ty) => Value::arbitrary_value_of_type(ty, u).map(Self::$TraitVariant),
                            )+
                        }
                    }
                    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {
                            Self::__FromInput(val) => val.to_serde(ctx).into_token_stream2(),
                            $(
                            Self::$TraitVariant(val) => val.value_to_serde(ctx).into_token_stream2(),
                            )+
                        }
                    }
                    crate::values::impl_pointer_value_to_program! {'_}
                }
                impl ValueSized for ValueMaybeFromInputOfTraitInputTypes {
                    type TypeSized = Self::Type;
                    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {
                            Self::__FromInput(val) => val.to_program(ctx).into_token_stream2(),
                            $(
                            Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
                            )+
                        }
                    }
                }
                impl Value for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type Type = TraitInputTypesNonGeneric;
                    fn ty(&self) -> Self::Type {
                        match self {$(
                            Self::$TraitVariant(val) => TraitInputTypesNonGeneric::$TraitVariant(val.ty()),
                        )+}
                    }

                    fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                        match ty {
                            $(
                            TraitInputTypesNonGeneric::$TraitVariant(ty) => Value::arbitrary_value_of_type(ty, u)
                                .map(Self::$TraitVariant),
                            )+
                        }
                    }
                    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_to_serde(ctx).into_token_stream2(),
                        )+}
                    }

                    crate::values::impl_pointer_value_to_program! {'_}
                }

                impl ValueSized for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type TypeSized = Self::Type;
                    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
                        )+}
                    }
                }

                impl ValueNotFromInput for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type TypeNonGeneric = Self::Type;
                    fn is_unreachable(&self) -> bool {
                        match self {$(
                            Self::$TraitVariant(val) => val.is_unreachable(),
                        )+}
                    }
                    crate::values::impl_pointer_value_not_from_input_to_into_tokens! {}
                }

                impl ValueNotFromInputSized for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type TypeNonGenericSized = Self::TypeNonGeneric;
                    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_not_from_input_to_into_tokens().into_token_stream2(),
                        )+}
                    }
                }

                #[cfg(remove)]
                #[derive(Debug, Clone, Arbitrary)]
                $vis enum TraitTypesNonGenericInputTypes {
                    $(
                    $TraitVariant(
                        <
                            <$VariantType as Type>::NonGeneric
                            as TypeNonGeneric
                        >::TopLevelInputTypeNonGeneric
                    ),
                    )+
                }

                #[cfg(remove)]
                #[derive(Debug, Clone, Arbitrary)]
                $vis enum ValueOfTraitTypesNonGenericInputTypes {
                    $(
                    $TraitVariant(
                        <<
                            <$VariantType as Type>::NonGeneric
                            as TypeNonGeneric
                        >::TopLevelInputTypeNonGeneric as TypeNonGenericSized>::ValueNotFromInputSized
                    ),
                    )+
                }

                #[cfg(remove)]
                impl Type for TraitTypesNonGenericInputTypes {
                    crate::types::impl_type_for_non_generic! {}
                    crate::types::impl_type_for_sized! {}
                }
                #[cfg(remove)]
                impl TypeSized for TraitTypesNonGenericInputTypes {
                    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
                    type NonGenericSized = Self::NonGeneric;
                }
                #[cfg(remove)]
                impl TypeNonGeneric for TraitTypesNonGenericInputTypes {
                    type ValueNotFromInput = ValueOfTraitTypesNonGenericInputTypes;
                    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
                        match self {
                            $(
                            Self::$TraitVariant(ty) => ty.type_non_generic_to_into_tokens().into_token_stream2(),
                            )+
                        }
                    }
                    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
                }
                #[cfg(remove)]
                impl TypeNonGenericSized for TraitTypesNonGenericInputTypes {
                    type ValueNotFromInputSized = Self::ValueNotFromInput;
                }

                #[cfg(remove)]
                impl TypeNonGenericIntoType<Self> for TraitTypesNonGenericInputTypes {
                    fn type_non_generic_into_type(self) -> Self {
                        self
                    }
                }

                #[cfg(remove)]
                impl Value for ValueOfTraitTypesNonGenericInputTypes {
                    type Type = TraitTypesNonGenericInputTypes;
                    fn ty(&self) -> Self::Type {
                        match self {$(
                            Self::$TraitVariant(val) => TraitTypesNonGenericInputTypes::$TraitVariant(val.ty()),
                        )+}
                    }

                    fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                        match ty {
                            $(
                            TraitTypesNonGenericInputTypes::$TraitVariant(ty) => Value::arbitrary_value_of_type(ty, u)
                                .map(Self::$TraitVariant),
                            )+
                        }
                    }
                    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_to_serde(ctx).into_token_stream2(),
                        )+}
                    }

                    crate::values::impl_pointer_value_to_program! {'_}
                }

                #[cfg(remove)]
                impl ValueSized for ValueOfTraitTypesNonGenericInputTypes {
                    type TypeSized = Self::Type;
                    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
                        )+}
                    }
                }

                #[cfg(remove)]
                impl ValueNotFromInput for ValueOfTraitTypesNonGenericInputTypes {
                    type TypeNonGeneric = Self::Type;
                    fn is_unreachable(&self) -> bool {
                        match self {$(
                            Self::$TraitVariant(val) => val.is_unreachable(),
                        )+}
                    }
                    crate::values::impl_pointer_value_not_from_input_to_into_tokens! {}
                }

                #[cfg(remove)]
                impl ValueNotFromInputSized for ValueOfTraitTypesNonGenericInputTypes {
                    type TypeNonGenericSized = Self::TypeNonGeneric;
                    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_not_from_input_to_into_tokens().into_token_stream2(),
                        )+}
                    }
                }
            } { /* $TraitName is Sized */ }}

            impl Value for ValueMaybeFromInputOfTraitTypes {
                type Type = TraitTypes;
                fn ty(&self) -> Self::Type {
                    match self {
                        Self::__FromInput(val) => TraitTypes::__Generic(
                            val.ty().clone()
                        ),
                        $(
                        Self::$TraitVariant(val) => TraitTypes::$TraitVariant(val.ty()),
                        )+
                    }
                }

                fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                    match ty {
                        TraitTypes::__Generic(ty) => Ok(Self::__FromInput(
                            expand_if_else! {
                                [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                                {ValueFromInputOfTraitMaybeSized::new(ty.clone())}
                                {ValueFromInputOfTrait::new(ty.clone())}
                            }
                        )),
                        $(
                        TraitTypes::$TraitVariant(ty) => Value::arbitrary_value_of_type(ty, u).map(Self::$TraitVariant),
                        )+
                    }
                }
                fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.to_serde(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(val) => val.value_to_serde(ctx).into_token_stream2(),
                        )+
                    }
                }

                fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.ref_value_to_program(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(val) => val.ref_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.box_value_to_program(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(val) => val.box_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.rc_value_to_program(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(val) => val.rc_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.arc_value_to_program(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(val) => val.arc_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
            }

            #[derive(Debug, Clone, Arbitrary, ::mutatis::Mutate)]
            #[mutatis(default_mutate = false)]
            $vis enum ValueNotFromInputOfTraitTypesNonGeneric {$(
                $TraitVariant(<<$VariantType as Type>::NonGeneric as TypeNonGeneric>::ValueNotFromInput),
            )+}

            #[derive(Default)]
            $vis struct ValueNotFromInputOfTraitTypesNonGenericMutatorDefault(Box<ValueNotFromInputOfTraitTypesNonGenericMutator<
                $(
                <<<$VariantType as Type>::NonGeneric as TypeNonGeneric>::ValueNotFromInput as ::mutatis::DefaultMutate>::DefaultMutate,
                )+
            >>);

            crate::utils::wrap_mutator! {
                |self: ValueNotFromInputOfTraitTypesNonGenericMutatorDefault| self.0,
                ValueType![ValueNotFromInputOfTraitTypesNonGeneric],
                |value| value,
                |value| value,
                ::core::convert::identity,
            }

            impl ::mutatis::DefaultMutate for ValueNotFromInputOfTraitTypesNonGeneric {
                type DefaultMutate = ValueNotFromInputOfTraitTypesNonGenericMutatorDefault;
            }

            impl Value for ValueNotFromInputOfTraitTypesNonGeneric {
                type Type = TraitTypesNonGeneric;
                fn ty(&self) -> Self::Type {
                    match self {$(
                        Self::$TraitVariant(val) => TraitTypesNonGeneric::$TraitVariant(val.ty()),
                    )+}
                }

                fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                    match ty {
                        $(
                        TraitTypesNonGeneric::$TraitVariant(ty) => Value::arbitrary_value_of_type(ty, u)
                            .map(Self::$TraitVariant),
                        )+
                    }
                }
                fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.value_to_serde(ctx).into_token_stream2(),
                    )+}
                }

                fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.ref_value_to_program(ctx).into_token_stream2(),
                    )+}
                }
                fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.box_value_to_program(ctx).into_token_stream2(),
                    )+}
                }
                fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.rc_value_to_program(ctx).into_token_stream2(),
                    )+}
                }
                fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.arc_value_to_program(ctx).into_token_stream2(),
                    )+}
                }
            }

            impl ValueNotFromInput for ValueNotFromInputOfTraitTypesNonGeneric {
                type TypeNonGeneric = Self::Type;
                fn is_unreachable(&self) -> bool {
                    match self {$(
                        Self::$TraitVariant(val) => val.is_unreachable(),
                    )+}
                }
                fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.ref_value_not_from_input_to_into_tokens().into_token_stream2(),
                    )+}
                }
                fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.box_value_not_from_input_to_into_tokens().into_token_stream2(),
                    )+}
                }
                fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.rc_value_not_from_input_to_into_tokens().into_token_stream2(),
                    )+}
                }
                fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.arc_value_not_from_input_to_into_tokens().into_token_stream2(),
                    )+}
                }
            }

            expand_if_not! {
                [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                impl TraitSized for $TraitName {
                    type TypesSized = Self::Types;
                }

                impl TypeSized for TraitTypes {
                    type ValueMaybeFromInputSized = ValueMaybeFromInputOfTraitTypes;
                    type NonGenericSized = TraitTypesNonGeneric;
                }
                impl TypeSized for TraitTypesNonGeneric {
                    type ValueMaybeFromInputSized = <Self as Type>::ValueMaybeFromInput;
                    type NonGenericSized = Self;
                }
                impl TypeNonGenericSized for TraitTypesNonGeneric {
                    type ValueNotFromInputSized = ValueNotFromInputOfTraitTypesNonGeneric;
                }

                impl ValueSized for ValueMaybeFromInputOfTraitTypes {
                    type TypeSized = Self::Type;
                    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {
                            Self::__FromInput(val) => val.to_program(ctx).into_token_stream2(),
                            $(
                            Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
                            )+
                        }
                    }
                }

                impl ValueSized for ValueNotFromInputOfTraitTypesNonGeneric {
                    type TypeSized = Self::Type;
                    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
                        )+}
                    }
                }
                impl ValueNotFromInputSized for ValueNotFromInputOfTraitTypesNonGeneric {
                    type TypeNonGenericSized = Self::TypeNonGeneric;
                    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                        match self {$(
                            Self::$TraitVariant(val) => val.value_not_from_input_to_into_tokens().into_token_stream2(),
                        )+}
                    }
                }
            }
        };
    };
    ({
        #[sized($TraitNameForSized:ident)]
        #[trait_bounds($($trait_bounds:tt)+)]
        $vis:vis enum $TraitName:ident {$(
            $(#[$not_sized:ident])?
            $TraitVariant:ident($VariantType:ty)
        ),+ $(,)?}
    }) => {
        // sized
        define! { @filter_out_not_sized {
            #[trait_bounds($($trait_bounds)+)]
            #[trait_maybe_sized($TraitName)]
            $vis enum $TraitNameForSized
        } {$(
            $(#[$not_sized])?
            $TraitVariant($VariantType),
        )+} {}}
        // unsized
        define! {{
            #[trait_bounds(?Sized + ::cjson_fuzz_tests::TypeFromInput + $($trait_bounds)+)]
            #[trait_sized($TraitNameForSized)]
            $vis enum $TraitName {$(
                $TraitVariant($VariantType),
            )+}
        }}
    };
    (@filter_out_not_sized {$($prefix:tt)+} {} $enum_body:tt) => {
        define! {{
            $($prefix)+ $enum_body
        }}
    };
    (@filter_out_not_sized $prefix:tt { #[not_sized] $TraitVariant:ident($VariantType:ty), $($rest:tt)* } $enum_body:tt) => {
        define! { @filter_out_not_sized $prefix { $($rest)* } $enum_body }
    };
    (@filter_out_not_sized $prefix:tt { $TraitVariant:ident($VariantType:ty), $($rest:tt)* } {$($enum_body:tt)*}) => {
        define! { @filter_out_not_sized $prefix { $($rest)* } { $($enum_body)* $TraitVariant($VariantType), } }
    };
}

define!({
    // Types that implement ToJson
    #[sized(SizedToJson)]
    #[trait_bounds(::cjson::ToJson + ::serde_core::Serialize)]
    pub(crate) enum ToJson {
        ByCopy(ImplTrait<ToJsonByCopyIntoJson>),
        Rc(TypeOfRc<ImplTrait<ToJson>>),
        Arc(TypeOfArc<ImplTrait<ToJson>>),
        #[not_sized]
        Slice(TypeOfSlice<ImplTrait<SizedRefImplIntoJson>>),
        Array(TypeOfArray<ImplTrait<SizedRefImplIntoJson>>),
        Vec(TypeOfVec<ImplTrait<SizedToJson>>),
        #[not_sized]
        Str(TypeOfStr),
        String(TypeOfString),
        Tuple(CJsonTuple<ImplTrait<SizedToJson>>),
        ChainArray(CJsonChainArray<ImplTrait<SizedToJsonArray>>),
        ChainObject(CJsonChainObject<ImplTrait<SizedToJsonObject>>),
        ChainString(CJsonChainString<ImplTrait<SizedToJsonString>>),
        CJsonEither(CJsonEither<ImplTrait<SizedToJson>>),
        ExternEither(ExternEither<ImplTrait<SizedToJson>>),
        Option(TypeOfOption<ImplTrait<SizedToJson>>),
    }
});

define!({
    #[sized(SizedToJsonArray)]
    #[trait_bounds(::cjson::ser::ToJsonArray + ::serde_core::Serialize)]
    pub(crate) enum ToJsonArray {
        ByCopy(ImplTrait<ToJsonArrayByCopyIntoJson>),
        Rc(TypeOfRc<ImplTrait<ToJsonArray>>),
        Arc(TypeOfArc<ImplTrait<ToJsonArray>>),
        #[not_sized]
        Slice(TypeOfSlice<ImplTrait<SizedRefImplIntoJson>>),
        Array(TypeOfArray<ImplTrait<SizedRefImplIntoJson>>),
        Vec(TypeOfVec<ImplTrait<SizedToJson>>),
        Tuple(CJsonTuple<ImplTrait<SizedToJson>>),
        ChainArray(CJsonChainArray<ImplTrait<SizedToJsonArray>>),
        CJsonEither(CJsonEither<ImplTrait<SizedToJsonArray>>),
    }
});

define!({
    #[sized(SizedToJsonObject)]
    #[trait_bounds(::cjson::ser::ToJsonObject + ::serde_core::Serialize)]
    pub(crate) enum ToJsonObject {
        ByCopy(ImplTrait<ToJsonObjectByCopyIntoJson>),
        Rc(TypeOfRc<ImplTrait<ToJsonObject>>),
        Arc(TypeOfArc<ImplTrait<ToJsonObject>>),
        ChainObject(CJsonChainObject<ImplTrait<SizedToJsonObject>>),
        CJsonEither(CJsonEither<ImplTrait<SizedToJsonObject>>),
        ExternEither(ExternEither<ImplTrait<SizedToJson>>),
    }
});

define!({
    #[sized(SizedToJsonString)]
    #[trait_bounds(::cjson::ser::ToJsonString + ::serde_core::Serialize)]
    pub(crate) enum ToJsonString {
        ByCopy(ImplTrait<ToJsonStringByCopyIntoJson>),
        #[not_sized]
        Str(TypeOfStr),
        String(TypeOfString),
        ChainString(CJsonChainString<ImplTrait<SizedToJsonString>>),
        CJsonEither(CJsonEither<ImplTrait<SizedToJsonString>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::ToJsonByCopyIntoJson + ::serde_core::Serialize)]
    pub(crate) enum ToJsonByCopyIntoJson {
        CJsonNever(NeverType<CJsonNever>),
        Bool(<bool as Value>::Type),
        Int(Int),
        Float(Float),
        FiniteFloat(FiniteFloat),
        EmptyArray(CJsonEmptyArray),
        EmptyObject(CJsonEmptyObject),
        JsonLiteral(JsonLiteral),
        // &impl ToJson
        Ref(TypeOfRef<ImplTrait<ToJson>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::ToJsonByCopyIntoJson<JsonKind = ::cjson::ser::json_kinds::Array> + ::serde_core::Serialize)]
    pub(crate) enum ToJsonArrayByCopyIntoJson {
        EmptyArray(CJsonEmptyArray),
        Ref(TypeOfRef<ImplTrait<ToJsonArray>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::ToJsonByCopyIntoJson<JsonKind = ::cjson::ser::json_kinds::Object> + ::serde_core::Serialize)]
    pub(crate) enum ToJsonObjectByCopyIntoJson {
        EmptyObject(CJsonEmptyObject),
        Ref(TypeOfRef<ImplTrait<ToJsonObject>>),
    }
});

#[derive(Debug, Clone, Copy)]
pub(crate) enum ToJsonStringByCopyIntoJson {}

impl Trait for ToJsonStringByCopyIntoJson {
    type Types = TypeOfRef<ImplTrait<ToJsonString>>;

    fn trait_bounds() -> impl IntoTokens {
        quote!(::cjson::ser::ToJsonByCopyIntoJson<JsonKind = ::cjson::ser::json_kinds::JsonString>)
    }

    type TraitSized = Self;
}

impl TraitSized for ToJsonStringByCopyIntoJson {
    type TypesSized = Self::Types;
}

define!({
    #[trait_bounds(::cjson::ser::IntoJson + ::serde_core::Serialize)]
    pub(crate) enum IntoJson {
        ByCopy(ImplTrait<ToJsonByCopyIntoJson>),
        Box(TypeOfBox<ImplTrait<IntoJson>>),
        Array(TypeOfArray<ImplTrait<IntoJson>>),
        Vec(TypeOfVec<ImplTrait<IntoJson>>),
        BoxSlice(TypeOfBox<TypeOfSlice<ImplTrait<IntoJson>>>),
        String(TypeOfString),
        // TextValue(GenericOrKnown<KnownImplIntoTextChunks>), // TODO:
        Tuple(CJsonTuple<ImplTrait<IntoJson>>),
        ArrayOfIter(CJsonArrayOfIter<ImplTrait<IntoIteratorItemImplIntoJson>>),
        ObjectOfIter(CJsonObjectOfIter<ImplTrait<IntoIteratorItemImplIntoJsonKeyColonValue>>),
        ChainArray(CJsonChainArray<ImplTrait<IntoJsonArray>>),
        ChainObject(CJsonChainObject<ImplTrait<IntoJsonObject>>),
        ChainString(CJsonChainString<ImplTrait<IntoJsonString>>),
        CJsonEither(CJsonEither<ImplTrait<IntoJson>>),
        ExternEither(ExternEither<ImplTrait<IntoJson>>),
        Option(TypeOfOption<ImplTrait<IntoJson>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::IntoJsonArray + ::serde_core::Serialize)]
    pub(crate) enum IntoJsonArray {
        ByCopy(ImplTrait<ToJsonArrayByCopyIntoJson>),
        Box(TypeOfBox<ImplTrait<IntoJsonArray>>),
        Array(TypeOfArray<ImplTrait<IntoJson>>),
        Vec(TypeOfVec<ImplTrait<IntoJson>>),
        BoxSlice(TypeOfBox<TypeOfSlice<ImplTrait<IntoJson>>>),
        Tuple(CJsonTuple<ImplTrait<IntoJson>>),
        ArrayOfIter(CJsonArrayOfIter<ImplTrait<IntoIteratorItemImplIntoJson>>),
        ChainArray(CJsonChainArray<ImplTrait<IntoJsonArray>>),
        CJsonEither(CJsonEither<ImplTrait<IntoJsonArray>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::IntoJsonObject + ::serde_core::Serialize)]
    pub(crate) enum IntoJsonObject {
        ByCopy(ImplTrait<ToJsonObjectByCopyIntoJson>),
        Box(TypeOfBox<ImplTrait<IntoJsonObject>>),
        ObjectOfIter(CJsonObjectOfIter<ImplTrait<IntoIteratorItemImplIntoJsonKeyColonValue>>),
        ChainObject(CJsonChainObject<ImplTrait<IntoJsonObject>>),
        CJsonEither(CJsonEither<ImplTrait<IntoJsonObject>>),
        ExternEither(ExternEither<ImplTrait<IntoJson>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::IntoJsonString + ::serde_core::Serialize)]
    pub(crate) enum IntoJsonString {
        ByCopy(ImplTrait<ToJsonStringByCopyIntoJson>),
        Box(TypeOfBox<ImplTrait<IntoJsonString>>),
        String(TypeOfString),
        ChainString(CJsonChainString<ImplTrait<IntoJsonString>>),
        CJsonEither(CJsonEither<ImplTrait<IntoJsonString>>),
    }
});

/// `T: ?Sized where for<'a> &'a T: IntoJson`
#[derive(Debug, Clone, Copy)]
pub(crate) enum RefImplIntoJson {}

impl Trait for RefImplIntoJson {
    type Types = ImplTrait<ToJson>;

    fn trait_bounds() -> impl IntoTokens {
        // TODO: where bounds or trait alias
        quote!(
            ?Sized
                + ::cjson_fuzz_tests::TypeFromInput
                + ::cjson::ser::ToJson
                + ::serde_core::Serialize
        )
    }

    type TraitSized = SizedRefImplIntoJson;
}

/// `T: Sized where for<'a> &'a T: IntoJson`
#[derive(Debug, Clone, Copy)]
pub(crate) enum SizedRefImplIntoJson {}

impl Trait for SizedRefImplIntoJson {
    type Types = ImplTrait<SizedToJson>;

    fn trait_bounds() -> impl IntoTokens {
        // TODO: where bounds or trait alias
        quote!(::cjson::ser::ToJson + ::serde_core::Serialize)
    }

    type TraitSized = Self;
}

impl TraitSized for SizedRefImplIntoJson {
    type TypesSized = Self::Types;
}

define!({
    #[trait_bounds(IntoIterator<Item: ::cjson::ser::IntoJson> + ::serde_core::Serialize)]
    pub(crate) enum IntoIteratorItemImplIntoJson {
        Array(TypeOfArray<ImplTrait<IntoJson>>),
        Vec(TypeOfVec<ImplTrait<IntoJson>>),
        BoxSlice(TypeOfBox<TypeOfSlice<ImplTrait<IntoJson>>>),
        // TODO: IterEmpty(TypeOfIterEmpty<IntoJson>),
        // TODO: IterOnce,
        RefSlice(TypeOfRef<TypeOfSlice<ImplTrait<SizedToJson>>>),
        // TODO: Ref(TypeOfRef<ImplTrait<RefIntoIteratorItemImplIntoJson>>),
    }
});

define!({
    #[trait_bounds(IntoIterator<Item: ::cjson::ser::IntoJsonKeyColonValue> + ::serde_core::Serialize)]
    pub(crate) enum IntoIteratorItemImplIntoJsonKeyColonValue {
        Array(TypeOfArray<ImplTrait<IntoJsonKeyColonValue>>),
        Vec(TypeOfVec<ImplTrait<IntoJsonKeyColonValue>>),
        BoxSlice(TypeOfBox<TypeOfSlice<ImplTrait<IntoJsonKeyColonValue>>>),
        // TODO: IterEmpty(TypeOfIterEmpty<IntoJson>),
        // TODO: IterOnce,
    }
});

define!({
    #[trait_bounds(::cjson::ser::IntoJsonKeyColonValue + ::serde_core::Serialize)]
    pub(crate) enum IntoJsonKeyColonValue {
        Tuple2(Tuple<(ImplTrait<IntoJsonString>, ImplTrait<IntoJson>)>),
    }
});
