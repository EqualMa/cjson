use core::fmt;

use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, quote};

use crate::{
    generic_type::GenericType,
    never_type::{DefineNeverType, NeverType},
    program::ProgramContext,
    types::{
        CJsonArrayOfIter, CJsonChainArray, CJsonChainObject, CJsonChainString, CJsonEither,
        CJsonEmptyArray, CJsonEmptyObject, CJsonObjectOfIter, CJsonTuple, ExternEither,
        FiniteFloat, Float, ImplTrait, Int, JsonLiteral, Tuple, Type, TypeNonGeneric,
        TypeNonGenericIntoType, TypeOfArc, TypeOfArray, TypeOfBox, TypeOfOption, TypeOfRc,
        TypeOfRef, TypeOfSlice, TypeOfStr, TypeOfString, TypeOfVec,
    },
    value_from_input::ValueFromInputOfTrait,
    values::{Value, ValueNotFromInput},
};

pub(crate) trait Trait: 'static + fmt::Debug + Clone + Copy {
    type Types: Type;

    fn trait_bounds() -> impl IntoTokens;
}

#[derive(Debug, Clone, Copy, Arbitrary)]
pub(crate) struct CJsonNever;

impl DefineNeverType for CJsonNever {
    fn paren_panic_args(&self) -> impl IntoTokens {
        quote! { ("initiating ::cjson::values::Never") }
    }

    fn ty(&self) -> impl IntoTokens {
        quote!(::cjson::values::Never)
    }
}

macro_rules! define {
    ({
        #[trait_bounds $paren_trait_bounds:tt]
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
            }

            #[derive(Debug, Clone, Arbitrary)]
            $vis enum TraitTypes {
                __Generic(GenericType<$TraitName>),
                $(
                $TraitVariant($VariantType),
                )+
            }

            impl Type for TraitTypes {
                type NonGeneric = TraitTypesNonGeneric;
                type ValueMaybeFromInput = ValueMaybeFromInputOfTraitTypes;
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
            }


            #[derive(Debug, Clone, Arbitrary)]
            $vis enum ValueMaybeFromInputOfTraitTypes {
                __FromInput(ValueFromInputOfTrait<$TraitName>),
                // $($VariantNever(ValueFromInput<>),)?
                $(
                $TraitVariant(<$VariantType as Type>::ValueMaybeFromInput),
                )+
            }

            impl Value for ValueMaybeFromInputOfTraitTypes {
                type Type = TraitTypes;
                fn ty(&self) -> Self::Type {
                    match self {
                        Self::__FromInput(val) => TraitTypes::__Generic(val.ty().clone()),
                        $(
                        Self::$TraitVariant(val) => TraitTypes::$TraitVariant(val.ty()),
                        )+
                    }
                }
                fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                    match ty {
                        TraitTypes::__Generic(ty) => Ok(Self::__FromInput(ValueFromInputOfTrait::new(ty.clone()))),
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
                fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => val.to_program(ctx).into_token_stream2(),
                        $(
                        Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn ref_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => { let val = val.to_program(ctx); quote!( &#val ).into_token_stream2() },
                        $(
                        Self::$TraitVariant(val) => val.ref_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn box_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => { let val = val.to_program(ctx); quote!( Box::new(#val) ).into_token_stream2() },
                        $(
                        Self::$TraitVariant(val) => val.box_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn rc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => { let val = val.to_program(ctx); quote!( ::std::rc::Rc::new(#val) ).into_token_stream2() },
                        $(
                        Self::$TraitVariant(val) => val.rc_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
                fn arc_value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {
                        Self::__FromInput(val) => { let val = val.to_program(ctx); quote!( ::std::sync::Arc::new(#val) ).into_token_stream2() },
                        $(
                        Self::$TraitVariant(val) => val.arc_value_to_program(ctx).into_token_stream2(),
                        )+
                    }
                }
            }

            #[derive(Debug, Clone, Arbitrary)]
            $vis enum TraitTypesNonGeneric {
                $(
                $TraitVariant(<$VariantType as Type>::NonGeneric),
                )+
            }

            impl Type for TraitTypesNonGeneric {
                crate::types::impl_type_for_non_generic! {}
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

            #[derive(Debug, Clone, Arbitrary)]
            $vis enum ValueNotFromInputOfTraitTypesNonGeneric {$(
                $TraitVariant(<<$VariantType as Type>::NonGeneric as TypeNonGeneric>::ValueNotFromInput),
            )+}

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
                fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.value_to_program(ctx).into_token_stream2(),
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
                fn is_unreachable(&self) -> bool {
                    match self {$(
                        Self::$TraitVariant(val) => val.is_unreachable(),
                    )+}
                }
                fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
                    match self {$(
                        Self::$TraitVariant(val) => val.value_not_from_input_to_into_tokens().into_token_stream2(),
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
            $vis enum $TraitNameForSized
        } {$(
            $(#[$not_sized])?
            $TraitVariant($VariantType),
        )+} {}}
        // unsized
        define! {{
            #[trait_bounds(?Sized + $($trait_bounds)+)]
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
        quote!(?Sized + ::cjson::ser::ToJson)
    }
}

/// `T: Sized where for<'a> &'a T: IntoJson`
#[derive(Debug, Clone, Copy)]
pub(crate) enum SizedRefImplIntoJson {}

impl Trait for SizedRefImplIntoJson {
    type Types = ImplTrait<SizedToJson>;

    fn trait_bounds() -> impl IntoTokens {
        // TODO: where bounds or trait alias
        quote!(::cjson::ser::ToJson)
    }
}

define!({
    #[trait_bounds(IntoIterator<Item: ::cjson::ser::IntoJson> + ::serde_core::Serialize)]
    pub(crate) enum IntoIteratorItemImplIntoJson {
        Array(TypeOfArray<ImplTrait<IntoJson>>),
        Vec(TypeOfVec<ImplTrait<IntoJson>>),
        BoxSlice(TypeOfBox<TypeOfSlice<ImplTrait<IntoJson>>>),
        // TODO: IterEmpty(TypeOfIterEmpty<IntoJson>),
        // TODO: IterOnce,
        RefSlice(TypeOfRef<TypeOfSlice<ImplTrait<ToJson>>>),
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
