use core::fmt;

use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    default_mutator::GenerateWithLimit,
    generic_type::{
        GenericType, GenericTypeToProgram, InputTypesOfGeneric, InputTypesOfGenericToProgram,
    },
    never_type::{DefineNeverType, NeverType},
    program::{GeneratingSampleInputs, ProgramContext},
    types::{
        CJsonArrayOfIter, CJsonChainArray, CJsonChainObject, CJsonChainString, CJsonEither,
        CJsonEmptyArray, CJsonEmptyObject, CJsonObjectOfIter, CJsonTuple, ExternEither,
        FiniteFloat, Float, GeneratedGenericType, Int, JsonLiteral, Tuple, Type, TypeInProgram,
        TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeOfArc, TypeOfArray,
        TypeOfBox, TypeOfOption, TypeOfRc, TypeOfRef, TypeOfSlice, TypeOfStr, TypeOfString,
        TypeOfVec, TypeSized,
    },
    value_from_input::{
        ValueFromInputOfTrait, ValueFromInputOfTraitInputTypes,
        ValueFromInputOfTraitInputTypesToProgram, ValueFromInputOfTraitMaybeSized,
        ValueFromInputOfTraitMaybeSizedToProgram, ValueFromInputOfTraitToProgram,
    },
    values::{
        ErasedValueInProgram, ErasedValueInProgramSized, Value, ValueInProgram,
        ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueNotFromInputSizedToProgram, ValueSized,
    },
};

#[derive(mutatis::Mutate)]
enum MyTest {
    A(u8),
    B(u16, String),
    C,
    D { a: i8, b: u8 },
}

macro_rules! AssertDefaultMutatorIsZeroSized {
    ($T:ty) => {
        $T
    };
}

macro_rules! before_mutate {
    ($EnumName:ident, $self:ident, $limit:ident, $mutations:ident, $value:ident $(,)?) => {
        #[cfg(trace_fuzz_mutate)]
        eprintln!("mutating {}", std::any::type_name_of_val($value));

        // if $limit.limited() {
        //     panic!("mutate");
        //     return Ok(());
        // }
        // _ = $limit.acquire();
    };
}

#[cfg(trace_fuzz_mutate)]
fn generate_helper<T>(msg: &str) -> Option<T> {
    eprintln!("generating {msg} type={}", std::any::type_name::<T>());
    None
}

macro_rules! define_simple_enum {
    (
        $(#$attr:tt)*
        $vis:vis enum $EnumName:ident $enum_body:tt
    ) => {
        $(#$attr)*
        $vis enum $EnumName $enum_body

        crate::simple_enum::impl_mutate_for_simple_enum! {{
            $vis enum $EnumName $enum_body
            DefaultMutateWrapper![crate::default_mutator::LazyMutator];
            before_mutate![before_mutate!];
            before_generate![__before_generate::before_generate!];
        }}
    };
}

#[cfg(test)]
mod tests;

type ImplTrait<T> = <T as Trait>::Types;

macro_rules! SmartSizedGenerator {
    ($T:ty) => {
        crate::utils::mutate::SmartSizedGenerator::<'static, $T>
    };
    ($T:ty) => {
        crate::utils::mutate::SmartSizedGenerator2::<
            'static,
            $T,
            <$T as ::mutatis::DefaultMutate>::DefaultMutate,
            { size_of::<<$T as ::mutatis::DefaultMutate>::DefaultMutate>() == 0 },
        >
    };
}

pub(crate) trait Trait: 'static + fmt::Debug + Clone + Copy {
    type Types: Type;

    fn trait_bounds() -> impl IntoTokens;

    type TraitSized: TraitSized;
}

pub(crate) trait TraitSized: Trait<Types = Self::TypesSized, TraitSized = Self> {
    type TypesSized: TypeSized;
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
pub(crate) struct CJsonNever;

impl crate::default_mutator::MutateWithNoLimit for CJsonNeverMutator {}
impl crate::default_mutator::GenerateWithNoLimit for CJsonNeverMutator {}
impl crate::default_mutator::DefaultMutateWithNoLimit for CJsonNever {}

impl DefineNeverType for CJsonNever {
    fn paren_panic_args(&self) -> impl IntoTokens + ToTokens {
        quote! { ("initiating ::cjson::values::Never") }
    }

    fn ty(&self) -> impl IntoTokens + ToTokens {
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

macro_rules! ident_list {
    (
        []
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[]
            ident_list[]
        $($($append)*)? }
    };
    (
        [$t0:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0]
            ident_list[__T0]
        $($($append)*)? }
    };
    (
        [$t0:tt $t1:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1]
            ident_list[__T0 __T1]
        $($($append)*)? }
    };
    // 3
    (
        [$t0:tt $t1:tt $t2:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2]
            ident_list[__T0 __T1 __T2]
        $($($append)*)? }
    };
    // 4
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3]
            ident_list[__T0 __T1 __T2 __T3]
        $($($append)*)? }
    };
    // 5
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3 $t4]
            ident_list[__T0 __T1 __T2 __T3 __T4]
        $($($append)*)? }
    };
    // 6
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3 $t4 $t5]
            ident_list[__T0 __T1 __T2 __T3 __T4 __T5]
        $($($append)*)? }
    };
    // 8
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7]
            ident_list[__T0 __T1 __T2 __T3 __T4 __T5 __T6 __T7]
        $($($append)*)? }
    };
    // 9
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $t8:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7 $t8]
            ident_list[__T0 __T1 __T2 __T3 __T4 __T5 __T6 __T7 __T8]
        $($($append)*)? }
    };
    // 13
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $t8:tt $t9:tt $t10:tt $t11:tt $t12:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7 $t8 $t9 $t10 $t11 $t12]
            ident_list[__T0 __T1 __T2 __T3 __T4 __T5 __T6 __T7 __T8 __T9 __T10 __T11 __T12]
        $($($append)*)? }
    };
    // 15
    (
        [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $t8:tt $t9:tt $t10:tt $t11:tt $t12:tt $t13:tt $t14:tt]
        macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    ) => {
        $($macro_bang)+ { $($($prepend)*)?
            tts[$t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7 $t8 $t9 $t10 $t11 $t12 $t13 $t14]
            ident_list[__T0 __T1 __T2 __T3 __T4 __T5 __T6 __T7 __T8 __T9 __T10 __T11 __T12 __T13 __T14]
        $($($append)*)? }
    };
    // (
    //     [$t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $t8:tt $t9:tt $t10:tt $t11:tt $t12:tt $t13:tt $t14:tt $t15:tt $t16:tt]
    //     macro_bang{$($macro_bang:tt)+} $(prepend{$($prepend:tt)*})? $(append{$($append:tt)*})?
    // ) => {
    //     $($macro_bang)+ { $($($prepend)*)?
    //         tts[$t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7 $t8 $t9 $t10 $t11 $t12 $t13 $t14 $t15 $t16]
    //         ident_list[__T0 __T1 __T2 __T3 __T4 __T5 __T6 __T7 __T8 __T9 __T10 __T11 __T12 __T13 __T14 __T15 __T16]
    //     $($($append)*)? }
    // };
}

macro_rules! define_value_to_program {
    (
        $(#$attr:tt)*
        $vis:vis enum $EnumName:ident
        TypeNonGeneric[$TypeNonGeneric:ty]
        $(from_input {$(<$from_input:lifetime>)? $FromInput:ident($FromInputTy:ty)})?
        $(Sized $Sized:tt)?
        tts[$({$Variant:ident $($bounds:tt)*})*]
        ident_list[$($Ident:ident)*]
        TraitNameForTrace $TraitNameForTrace:ident
    ) => {
        $(#$attr)*
        $vis enum $EnumName <$($($from_input,)?)? $($Ident : $($bounds)*,)*> {
            $($FromInput($FromInputTy),)?
            $($Variant($Ident),)*
        }

        impl<$($($from_input,)?)? $($Ident : $($bounds)*,)*> ValueInProgram for $EnumName<$($($from_input,)?)? $($Ident,)*> {
            fn ty(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.ty().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.ty().into_token_stream2(),
                    )*
                }
            }

            fn to_expr_of_ref(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.to_expr_of_ref().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.to_expr_of_ref().into_token_stream2(),
                    )*
                }
            }
            fn to_expr_of_box(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.to_expr_of_box().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.to_expr_of_box().into_token_stream2(),
                    )*
                }
            }
            fn to_expr_of_rc(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.to_expr_of_rc().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.to_expr_of_rc().into_token_stream2(),
                    )*
                }
            }
            fn to_expr_of_arc(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.to_expr_of_arc().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.to_expr_of_arc().into_token_stream2(),
                    )*
                }
            }

            fn to_serde_expr(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.to_serde_expr().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.to_serde_expr().into_token_stream2(),
                    )*
                }
            }
            fn to_serde_json_value_expr(&self) -> impl IntoTokens {
                match self {
                    $(
                    Self::$FromInput(this) => this.to_serde_json_value_expr().into_token_stream2(),
                    )?
                    $(
                    Self::$Variant(this) => this.to_serde_json_value_expr().into_token_stream2(),
                    )*
                }
            }

            type TypeNonGeneric = $TypeNonGeneric;

            fn generate_sample_inputs(
                &self,
                ty: &Self::TypeNonGeneric,
                g: GeneratingSampleInputs<'_>,
            ) -> mutatis::Result<()> {
                #[cfg(trace_fuzz_mutate)]
                eprintln!(
                    concat!("ValueInProgram::generate_sample_inputs for ", stringify!($TraitNameForTrace), " ", stringify!($EnumName), "::{}::<{}>"),
                    match self {
                        $(
                        Self::$FromInput(_) => stringify!($FromInput),
                        )?
                        $(
                        Self::$Variant(_) => stringify!($Variant),
                        )*
                    },
                    match self {
                        $(
                        Self::$FromInput(val) => ::core::any::type_name_of_val(val),
                        )?
                        $(
                        Self::$Variant(val) => ::core::any::type_name_of_val(val),
                        )*
                    },
                );
                let res = match self {
                    $(
                    Self::$FromInput(this) => this.generate_sample_inputs(ty, g),
                    )?
                    $(
                    Self::$Variant(this) => {
                        let Self::TypeNonGeneric::$Variant(ty) = ty else {
                            unreachable!()
                        };
                        this.generate_sample_inputs(ty, g)
                    },
                    )*
                };

                #[cfg(trace_fuzz_mutate)]
                eprintln!("ValueInProgram::generate_sample_inputs done");

                res
            }
        }

        expand_if_else! {[$($Sized)?]{
            impl<$($($from_input,)?)? $($Ident : $($bounds)*,)*> ValueInProgramSized for $EnumName<$($($from_input,)?)? $($Ident,)*> {
                fn to_expr(&self) -> impl IntoTokens {
                    match self {
                        $(
                        Self::$FromInput(this) => this.to_expr().into_token_stream2(),
                        )?
                        $(
                        Self::$Variant(this) => this.to_expr().into_token_stream2(),
                        )*
                    }
                }
            }
        }{}}
    };
}

macro_rules! define_before_generate {
    ({$_:tt} $TraitName:ident $LimitedGenerateVariant:ident) => {
        mod __before_generate {
            macro_rules! before_generate {
                ($EnumName:ident, $self:ident, $limit:ident, $cx:ident $_(,)?) => {
                    #[cfg(trace_fuzz_mutate)]
                    if let Some(v) = generate_helper(concat!(
                        "TraitName=",
                        stringify!($TraitName),
                        "::",
                        stringify!($LimitedGenerateVariant),
                        " EnumName=",
                        stringify!($EnumName),
                    )) {
                        return Ok(v);
                    }

                    if $limit.acquire().is_err() {
                        return <_ as GenerateWithLimit<_>>::generate_with_limit(
                            &mut $self.$LimitedGenerateVariant,
                            $limit,
                            $cx,
                        )
                        .map(|v| $EnumName::$LimitedGenerateVariant(v.into()));
                    }
                };
            }

            pub(super) use before_generate;
        }
    };
}

macro_rules! define {
    ({
        #[trait_bounds $paren_trait_bounds:tt]
        $(#[trait_sized($TraitNameForSized:ty)])?
        $(#[trait_maybe_sized($TraitNameForMaybeSized:ident)])?
        #[limited_generate_variant($LimitedGenerateVariant:ident)]
        $vis:vis enum $TraitName:ident {$(
            // $(#$trait_variant_attr:tt)*
            $TraitVariant:ident($VariantType:ty)
        ),+ $(,)?}
    }) => {
        #[derive(Debug, Clone, Copy)]
        $vis enum $TraitName {}

        const _: () = {
            define_before_generate! {{$} $TraitName $LimitedGenerateVariant}

            // crate::utils::impl_many! {
            //     impl<__> LimitedGenerate for each_of![TraitTypes] {
            //         fn limited_generate(mutator: &mut Self::DefaultMutateWithLimit, cx: &mut mutatis::Context) -> ::mutatis::Result<Self>
            //     }
            // }

            impl Trait for $TraitName {
                type Types = TraitTypes;
                fn trait_bounds() -> impl IntoTokens {
                    ::typed_quote::quote! $paren_trait_bounds
                }
                type TraitSized = expand_ty_or![[$($TraitNameForSized)?] Self];
            }

            define_simple_enum! {
            #[derive(Debug, Clone, PartialEq, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
            $vis enum TraitTypes {
                __Generic(GenericType<$TraitName>),
                $(
                $TraitVariant(Box<$VariantType>),
                )+
            }
            }

            // ident_list! {
            //     [$({$TraitVariant TypeInProgram<TypeNonGeneric = <$VariantType as Type>::NonGeneric>})+]
            //     macro_bang { define_enum_to_program! }
            //     prepend {
            //         $vis enum TraitTypesToProgram
            //         generic {
            //             __Generic(GenericTypeToProgram<$TraitName>)
            //         }
            //         TypeNonGeneric { TraitTypesNonGeneric }
            //     }
            //     append { TraitNameForTrace $TraitName }
            // }

            $vis enum TraitTypesToProgram<'a> {
                __Generic(GenericTypeToProgram<$TraitName>),
                $(
                $TraitVariant(Box<
                    <$VariantType as Type>::TypeToProgram<'a>
                >),
                )+
            }

            impl TypeInProgram for TraitTypesToProgram<'_> {
                fn to_ty(&self) -> impl IntoTokens {
                    match self {
                        Self::__Generic(this) => this.to_ty().into_token_stream2(),
                        $(
                        Self::$TraitVariant(this) => this.to_ty().into_token_stream2(),
                        )*
                    }
                }

                type TypeNonGeneric = TraitTypesNonGeneric;

                fn generate_sample_inputs<'a, 'g>(
                    &'a self,
                    g: GeneratingSampleInputs<'g>,
                ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
                    #[cfg(trace_fuzz_mutate)]
                    eprintln!(concat!("TypeInProgram::generate_sample_inputs for ", stringify!($TraitName), " TraitInputTypesToProgram"));
                    match self {
                        Self::__Generic(this) => this.generate_sample_inputs(g).map(|v| v.into_owned()),
                        $(
                        Self::$TraitVariant(this) => this.generate_sample_inputs(g).map(|v| <Self::TypeNonGeneric>::$TraitVariant(Box::new(v.into_owned()))),
                        )*
                    }.map(GeneratedGenericType::Owned)
                }
            }

            impl Type for TraitTypes {
                type ValueMaybeFromInput = ValueMaybeFromInputOfTraitTypes;
                type NonGeneric = TraitTypesNonGeneric;
                type TypeToProgram<'a> = TraitTypesToProgram<'a>;
                fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
                    match self {
                        Self::__Generic(ty) => TraitTypesToProgram::__Generic(ty.to_program(ctx)),
                        $(
                        Self::$TraitVariant(ty) => TraitTypesToProgram::$TraitVariant(
                            Box::new(ty.type_to_program(ctx))
                        ),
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
                                Box::new(<$VariantType as Type>::type_from_top_level_input(
                                    ty
                                ))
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

            define_simple_enum! {
            #[derive(Debug, Clone, PartialEq, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
            $vis enum TraitTypesNonGeneric {
                $(
                $TraitVariant(Box<<$VariantType as Type>::NonGeneric>),
                )+
            }
            }

            impl Type for TraitTypesNonGeneric {
                type TypeToProgram<'a> = crate::types::TypeNonGenericToProgramFn<'a, Self>;
                crate::types::impl_type_for_non_generic! {}
                expand_if_else! { [$($TraitNameForSized)?] {
                    type TopLevelInputType = TraitInputTypesNonGeneric;
                    fn type_from_top_level_input(ty: &Self::TopLevelInputType) -> Self {
                        match ty {
                            $(
                            TraitInputTypesNonGeneric::$TraitVariant(ty) => Self::$TraitVariant(Box::new(
                                <<$VariantType as Type>::NonGeneric as Type>::type_from_top_level_input(ty)
                            )),
                            )+
                        }
                    }
                    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
                        match self {
                            $(
                            Self::$TraitVariant(ty) => TraitInputTypesNonGeneric::$TraitVariant(Box::new(
                                <<$VariantType as Type>::NonGeneric as Type>::type_into_top_level_input(ty)
                            )),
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
                fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
                    crate::types::TypeNonGenericToProgram(self, |this| {
                        match this {$(
                            Self::$TraitVariant(ty) => ty.type_non_generic_to_program().to_ty().into_token_stream2(),
                        )+}
                    })
                }
                type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
            }

            impl TypeNonGenericIntoType<TraitTypes> for TraitTypesNonGeneric {
                fn type_non_generic_into_type(self) -> TraitTypes {
                    match self {
                        $(
                        Self::$TraitVariant(ty) => TraitTypes::$TraitVariant(
                            Box::new(ty.type_non_generic_into_type())
                        ),
                        )+
                    }
                }
            }

            impl TypeNonGenericIntoType<TraitTypesNonGeneric> for TraitTypesNonGeneric {
                fn type_non_generic_into_type(self) -> TraitTypesNonGeneric {
                    self
                }
            }

            define_simple_enum! {
            #[derive(Debug, Clone, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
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
                $TraitVariant(Box<<$VariantType as Type>::ValueMaybeFromInput>),
                )+
            }
            }

            expand_if_else! { [$($TraitNameForSized)?] {
                define_simple_enum! {
                // $TraitName might not be Sized
                #[derive(Debug, Clone, PartialEq, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
                    $vis enum TraitInputTypes {
                    __Generic(InputTypesOfGeneric<$TraitName>),
                    $(
                    $TraitVariant(<$VariantType as Type>::TopLevelInputType),
                    )+
                }
                }

                define_simple_enum! {
                #[derive(Debug, Clone, PartialEq, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
                    $vis enum TraitInputTypesNonGeneric {
                    $(
                    $TraitVariant(
                        Box<
                        <
                            <$VariantType as Type>::TopLevelInputType
                            as TypeSized
                        >::NonGenericSized
                        >
                    ),
                    )+
                }
                }

                define_simple_enum! {
                #[derive(Debug, Clone, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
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
                }

                define_simple_enum! {
                #[derive(Debug, Clone, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
                    $vis enum ValueNotFromInputOfTraitInputTypesNonGeneric {$(
                    $TraitVariant(Box<
                        <<
                            <$VariantType as Type>::TopLevelInputType
                            as TypeSized
                        >::NonGenericSized as TypeNonGenericSized>::ValueNotFromInputSized
                    >),
                )+}
                }

                // ident_list! {
                //     [$({
                //         $TraitVariant
                //         TypeInProgram<
                //             TypeNonGeneric = <
                //                 <$VariantType as Type>::TopLevelInputType
                //                 as Type
                //             >::NonGeneric
                //         >
                //     })+]
                //     macro_bang { define_enum_to_program! }
                //     prepend {
                //         $vis enum TraitInputTypesToProgram
                //         generic {
                //             __Generic(InputTypesOfGenericToProgram<$TraitName>)
                //         }
                //         TypeNonGeneric { TraitInputTypesNonGeneric }
                //     }
                //     append { TraitNameForTrace $TraitName }
                // }

                $vis enum TraitInputTypesToProgram<'a> {
                    __Generic(InputTypesOfGenericToProgram<$TraitName>),
                    $(
                    $TraitVariant(Box<
                        <<$VariantType as Type>::TopLevelInputType as Type>::TypeToProgram<'a>
                    >),
                    )+
                }

                impl TypeInProgram for TraitInputTypesToProgram<'_> {
                    fn to_ty(&self) -> impl IntoTokens {
                        match self {
                            Self::__Generic(this) => this.to_ty().into_token_stream2(),
                            $(
                            Self::$TraitVariant(this) => this.to_ty().into_token_stream2(),
                            )*
                        }
                    }

                    type TypeNonGeneric = TraitInputTypesNonGeneric;

                    fn generate_sample_inputs<'a, 'g>(
                        &'a self,
                        g: GeneratingSampleInputs<'g>,
                    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
                        #[cfg(trace_fuzz_mutate)]
                        eprintln!(concat!("TypeInProgram::generate_sample_inputs for ", stringify!($TraitName), " TraitInputTypesToProgram"));
                        match self {
                            Self::__Generic(this) => this.generate_sample_inputs(g).map(|v| v.into_owned()),
                            $(
                            Self::$TraitVariant(this) => this.generate_sample_inputs(g).map(|v| <Self::TypeNonGeneric>::$TraitVariant(Box::new(v.into_owned()))),
                            )*
                        }.map(GeneratedGenericType::Owned)
                    }
                }

                impl Type for TraitInputTypes {
                    type ValueMaybeFromInput = ValueMaybeFromInputOfTraitInputTypes;
                    type NonGeneric = TraitInputTypesNonGeneric;
                    type TypeToProgram<'a> = TraitInputTypesToProgram<'a>;
                    fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
                        match self {
                            Self::__Generic(ty) => TraitInputTypesToProgram::__Generic(ty.to_program(ctx)),
                            $(
                            Self::$TraitVariant(ty) => TraitInputTypesToProgram::$TraitVariant(
                                Box::new(
                                    <<$VariantType as Type>::TopLevelInputType as Type>::type_to_program(ty, ctx)
                                )
                            ),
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
                    type TypeToProgram<'a> = crate::types::TypeNonGenericToProgramFn<'a, Self>;
                    crate::types::impl_type_for_non_generic! {}
                    crate::types::impl_type_for_sized! {}
                }
                impl TypeSized for TraitInputTypesNonGeneric {
                    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
                    type NonGenericSized = Self::NonGeneric;
                }

                impl TypeNonGeneric for TraitInputTypesNonGeneric {
                    type ValueNotFromInput = ValueNotFromInputOfTraitInputTypesNonGeneric;
                    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
                        crate::types::TypeNonGenericToProgram(self, |this| {
                            match this { $(
                                Self::$TraitVariant(ty) => ty.type_non_generic_to_program().to_ty().into_token_stream2(),
                            )+ }
                        })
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

                    fn generate_value_of_type(
                        ty: &Self::Type,
                        limit: &mut crate::default_mutator::Limit,
                        cx: &mut ::mutatis::Context,
                    ) -> ::mutatis::Result<Self> {
                        match ty {
                            TraitInputTypes::__Generic(ty) => Ok(Self::__FromInput(
                                ValueFromInputOfTraitInputTypes::new(ty.clone())
                            )),
                            $(
                            TraitInputTypes::$TraitVariant(ty) => Value::generate_value_of_type(ty, limit, cx).map(Self::$TraitVariant),
                            )+
                        }
                    }

                    fn mutate_without_mutating_type(
                        &mut self,
                        limit: &mut crate::default_mutator::Limit,
                        mutations: &mut ::mutatis::Candidates,
                    ) -> ::mutatis::Result<()> {
                        match self {
                            Self::__FromInput(_) => Ok(()),
                            $(
                            Self::$TraitVariant(val) => val.mutate_without_mutating_type(limit, mutations),
                            )+
                        }
                    }

                    crate::values::impl_pointer_value_to_program! {'_}
                }

                ident_list! {
                    [$({
                        $TraitVariant
                        ValueInProgramSized<TypeNonGeneric = <
                            <$VariantType as Type>::TopLevelInputType
                            as TypeSized
                        >::NonGenericSized>
                    })+]
                    macro_bang { define_value_to_program! }
                    prepend {
                        $vis enum ValueMaybeFromInputOfTraitInputTypesToProgram
                        TypeNonGeneric[TraitInputTypesNonGeneric]
                        from_input {
                            <'a>
                            __FromInput(ValueFromInputOfTraitInputTypesToProgram<'a, $TraitName>)
                        }
                        Sized {}
                    }
                    append { TraitNameForTrace $TraitName }
                }

                impl ValueSized for ValueMaybeFromInputOfTraitInputTypes {
                    type TypeSized = Self::Type;
                    fn value_sized_to_program<'a, 'b>(
                        &'a self,
                        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
                        ctx: ProgramContext<'_, '_>,
                    ) -> impl use<'a, 'b> + ValueInProgramSized<
                        TypeNonGeneric = <Self::TypeSized as TypeSized>::NonGenericSized
                    > {
                        match self {
                            Self::__FromInput(val) => ValueMaybeFromInputOfTraitInputTypesToProgram::__FromInput({
                                let TraitInputTypesToProgram::__Generic(ty) = ty else {
                                    unreachable!()
                                };
                                val.to_program(ty, ctx)
                            }),
                            $(
                            Self::$TraitVariant(val) => ValueMaybeFromInputOfTraitInputTypesToProgram::$TraitVariant(
                                Box::new({
                                    let TraitInputTypesToProgram::$TraitVariant(ty) = ty else {
                                        unreachable!()
                                    };
                                    val.value_sized_to_program(ty, ctx)
                                }) as Box<dyn ErasedValueInProgramSized<ErasedTypeNonGeneric = _>>
                            ),
                            )+
                        }
                    }
                }
                impl Value for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type Type = TraitInputTypesNonGeneric;
                    fn ty(&self) -> Self::Type {
                        match self { $(
                            Self::$TraitVariant(val) => TraitInputTypesNonGeneric::$TraitVariant(Box::new(val.ty())),
                        )+ }
                    }

                    fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                        match ty {
                            $(
                            TraitInputTypesNonGeneric::$TraitVariant(ty) => <<<
                                <$VariantType as Type>::TopLevelInputType
                                as TypeSized
                            >::NonGenericSized as TypeNonGenericSized>::ValueNotFromInputSized as Value>::arbitrary_value_of_type(ty, u)
                                .map(Box::new).map(Self::$TraitVariant),
                            )+
                        }
                    }

                    fn generate_value_of_type(
                        ty: &Self::Type,
                        limit: &mut crate::default_mutator::Limit,
                        cx: &mut ::mutatis::Context,
                    ) -> ::mutatis::Result<Self> {
                        match ty {
                            $(
                            TraitInputTypesNonGeneric::$TraitVariant(ty) => <<<
                                <$VariantType as Type>::TopLevelInputType
                                as TypeSized
                            >::NonGenericSized as TypeNonGenericSized>::ValueNotFromInputSized as Value>::generate_value_of_type(ty, limit, cx)
                                .map(Box::new).map(Self::$TraitVariant),
                            )+
                        }
                    }

                    fn mutate_without_mutating_type(
                        &mut self,
                        limit: &mut crate::default_mutator::Limit,
                        mutations: &mut ::mutatis::Candidates,
                    ) -> ::mutatis::Result<()> {
                        match self {
                            $(
                            Self::$TraitVariant(val) => val.mutate_without_mutating_type(limit, mutations),
                            )+
                        }
                    }

                    crate::values::impl_pointer_value_to_program! {'_}
                }

                impl ValueSized for ValueNotFromInputOfTraitInputTypesNonGeneric {
                    type TypeSized = Self::Type;
                    crate::values::impl_value_sized_to_program_not_from_input! {}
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
                    fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized<
                        TypeNonGeneric = Self::TypeNonGenericSized
                    > {
                        match self {$(
                            Self::$TraitVariant(val) => {
                                let val = val.value_not_from_input_sized_to_program();
                                let ty = val.ty().into_token_stream2();
                                let expr = val.to_expr().into_token_stream2();
                                let serde = val.to_serde_expr().into_token_stream2();
                                ValueNotFromInputSizedToProgram { ty, expr, serde, _tng: core::marker::PhantomData }
                            },
                        )+}
                    }
                }
            } { /* $TraitName is Sized */ }}

            expand_if_else! {
                [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                {
                    ident_list! {
                        [$({
                            $TraitVariant
                            ValueInProgram<TypeNonGeneric = <$VariantType as Type>::NonGeneric>
                        })+]
                        macro_bang { define_value_to_program! }
                        prepend {
                            $vis enum ValueMaybeFromInputOfTraitTypesToProgram
                            TypeNonGeneric[TraitTypesNonGeneric]
                            from_input {
                                <'a>
                                __FromInput(ValueFromInputOfTraitMaybeSizedToProgram<'a, $TraitName>)
                            }
                        }
                        append { TraitNameForTrace $TraitName }
                    }
                }
                {
                    ident_list! {
                        [$({
                            $TraitVariant
                            ValueInProgramSized<TypeNonGeneric = <$VariantType as TypeSized>::NonGenericSized>
                        })+]
                        macro_bang { define_value_to_program! }
                        prepend {
                            $vis enum ValueMaybeFromInputOfTraitTypesToProgram
                            TypeNonGeneric[TraitTypesNonGeneric]
                            from_input {
                                <'a>
                                __FromInput(ValueFromInputOfTraitToProgram<'a, $TraitName>)
                            }
                            Sized {}
                        }
                        append { TraitNameForTrace $TraitName }
                    }
                }
            }

            impl ValueMaybeFromInputOfTraitTypes {
                fn impl_to_program<'a, 'b>(
                    &'a self,
                    ty: &'a TraitTypesToProgram<'b>,
                    ctx: ProgramContext<'_, '_>
                ) ->
                    expand_if_else! {
                        [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                        {impl use<'_> + ValueInProgram<TypeNonGeneric = TraitTypesNonGeneric>}
                        {impl use<'_> + ValueInProgramSized<TypeNonGeneric = TraitTypesNonGeneric>}
                    }
                {
                    expand_if_else! {
                        [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                        {match self {
                            Self::__FromInput(this) => ValueMaybeFromInputOfTraitTypesToProgram::__FromInput({
                                let TraitTypesToProgram::__Generic(ty) = ty else {
                                    unreachable!()
                                };
                                this.to_program(ty, ctx)
                            }),
                            $(
                            Self::$TraitVariant(this) => ValueMaybeFromInputOfTraitTypesToProgram::$TraitVariant(
                                Box::new({
                                    let TraitTypesToProgram::$TraitVariant(ty) = ty else {
                                        unreachable!()
                                    };
                                    this.value_to_program(ty, ctx)
                                }) as Box<dyn ErasedValueInProgram<ErasedTypeNonGeneric = _>>
                            ),
                            )+
                        }}
                        {match self {
                            Self::__FromInput(this) => ValueMaybeFromInputOfTraitTypesToProgram::__FromInput({
                                let TraitTypesToProgram::__Generic(ty) = ty else {
                                    unreachable!()
                                };
                                this.to_program(ty, ctx)
                            }),
                            $(
                            Self::$TraitVariant(this) => ValueMaybeFromInputOfTraitTypesToProgram::$TraitVariant(
                                Box::new({
                                    let TraitTypesToProgram::$TraitVariant(ty) = ty else {
                                        unreachable!()
                                    };
                                    this.value_sized_to_program(ty, ctx)
                                }) as Box<dyn ErasedValueInProgramSized<ErasedTypeNonGeneric = _>>
                            ),
                            )+
                        }}
                    }
                }
            }

            impl Value for ValueMaybeFromInputOfTraitTypes {
                type Type = TraitTypes;
                fn ty(&self) -> Self::Type {
                    match self {
                        Self::__FromInput(val) => TraitTypes::__Generic(
                            val.ty().clone()
                        ),
                        $(
                        Self::$TraitVariant(val) => TraitTypes::$TraitVariant(
                            Box::new(val.ty())
                        ),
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
                        TraitTypes::$TraitVariant(ty) => <<$VariantType as Type>::ValueMaybeFromInput as Value>::arbitrary_value_of_type(ty, u).map(Box::new).map(Self::$TraitVariant),
                        )+
                    }
                }

                fn generate_value_of_type(
                    ty: &Self::Type,
                    limit: &mut crate::default_mutator::Limit,
                    cx: &mut ::mutatis::Context,
                ) -> ::mutatis::Result<Self> {
                    match ty {
                        TraitTypes::__Generic(ty) => Ok(Self::__FromInput(
                            expand_if_else! {
                                [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                                {ValueFromInputOfTraitMaybeSized::new(ty.clone())}
                                {ValueFromInputOfTrait::new(ty.clone())}
                            }
                        )),
                        $(
                        TraitTypes::$TraitVariant(ty) => <<$VariantType as Type>::ValueMaybeFromInput as Value>::generate_value_of_type(ty, limit, cx).map(Box::new).map(Self::$TraitVariant),
                        )+
                    }
                }

                fn mutate_without_mutating_type(
                    &mut self,
                    limit: &mut crate::default_mutator::Limit,
                    mutations: &mut ::mutatis::Candidates,
                ) -> ::mutatis::Result<()> {
                    match self {
                        Self::__FromInput(_) => Ok(()),
                        $(
                        Self::$TraitVariant(val) => val.mutate_without_mutating_type(limit, mutations),
                        )+
                    }
                }

                fn value_to_program<'a, 'b>(
                    &'a self,
                    ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
                    ctx: ProgramContext<'_, '_>,
                ) -> impl use<'a, 'b> + ValueInProgram<TypeNonGeneric = TraitTypesNonGeneric> {
                    self.impl_to_program(ty, ctx)
                }
            }

            define_simple_enum! {
            #[derive(Debug, Clone, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
            $vis enum ValueNotFromInputOfTraitTypesNonGeneric {$(
                $TraitVariant(Box<<<$VariantType as Type>::NonGeneric as TypeNonGeneric>::ValueNotFromInput>),
            )+}
            }

            impl Value for ValueNotFromInputOfTraitTypesNonGeneric {
                type Type = TraitTypesNonGeneric;
                fn ty(&self) -> Self::Type {
                    match self {$(
                        Self::$TraitVariant(val) => TraitTypesNonGeneric::$TraitVariant(Box::new(val.ty())),
                    )+}
                }

                fn arbitrary_value_of_type(ty: &<Self as Value>::Type, u: &mut ::arbitrary::Unstructured<'_>) -> ::arbitrary::Result<Self> {
                    match ty {
                        $(
                        TraitTypesNonGeneric::$TraitVariant(ty) => <<<$VariantType as Type>::NonGeneric as TypeNonGeneric>::ValueNotFromInput as Value>::arbitrary_value_of_type(ty, u)
                            .map(Box::new).map(Self::$TraitVariant),
                        )+
                    }
                }

                fn generate_value_of_type(
                    ty: &Self::Type,
                    limit: &mut crate::default_mutator::Limit,
                    cx: &mut ::mutatis::Context,
                ) -> ::mutatis::Result<Self> {
                    match ty {
                        $(
                        TraitTypesNonGeneric::$TraitVariant(ty) => <<<$VariantType as Type>::NonGeneric as TypeNonGeneric>::ValueNotFromInput as Value>::generate_value_of_type(ty, limit, cx)
                            .map(Box::new).map(Self::$TraitVariant),
                        )+
                    }
                }

                fn mutate_without_mutating_type(
                    &mut self,
                    limit: &mut crate::default_mutator::Limit,
                    mutations: &mut ::mutatis::Candidates,
                ) -> ::mutatis::Result<()> {
                    match self {
                        $(
                        Self::$TraitVariant(val) => val.mutate_without_mutating_type(limit, mutations),
                        )+
                    }
                }

                fn value_to_program<'a, 'b>(
                    &'a self,
                    _: &'a <Self::Type as Type>::TypeToProgram<'b>,
                    _: ProgramContext<'_, '_>,
                ) -> impl use<'a, 'b> + ValueInProgram<TypeNonGeneric = TraitTypesNonGeneric> {
                    self.value_not_from_input_to_program()
                }
            }

            expand_if_else! {
                [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                {
                    ident_list! {
                        [$({
                            $TraitVariant
                            ValueInProgram<TypeNonGeneric = <$VariantType as Type>::NonGeneric>
                        })+]
                        macro_bang { define_value_to_program! }
                        prepend {
                            $vis enum ValueNotFromInputOfTraitTypesNonGenericToProgram
                            TypeNonGeneric[TraitTypesNonGeneric]
                        }
                        append { TraitNameForTrace $TraitName }
                    }
                }
                {}
            }

            impl ValueNotFromInput for ValueNotFromInputOfTraitTypesNonGeneric {
                type TypeNonGeneric = Self::Type;
                fn is_unreachable(&self) -> bool {
                    match self {$(
                        Self::$TraitVariant(val) => val.is_unreachable(),
                    )+}
                }
                fn value_not_from_input_to_program(&self) -> impl ValueInProgram<TypeNonGeneric = TraitTypesNonGeneric> {
                    expand_if_else! {
                        [$($TraitNameForSized)?] // missing $TraitNameForSized means $TraitName is Sized
                        {
                            match self {$(
                                Self::$TraitVariant(val) => ValueNotFromInputOfTraitTypesNonGenericToProgram::$TraitVariant(
                                    Box::new(val.value_not_from_input_to_program()) as Box<dyn ErasedValueInProgram<ErasedTypeNonGeneric = _>>
                                ),
                            )+}
                        }
                        {
                            self.value_not_from_input_sized_to_program()
                        }
                    }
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
                    fn value_sized_to_program<'a, 'b>(
                        &'a self,
                        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
                        ctx: ProgramContext<'_, '_>,
                    ) -> impl use<'a, 'b> + ValueInProgramSized<TypeNonGeneric = TraitTypesNonGeneric> {
                        self.impl_to_program(ty, ctx)
                    }
                }

                impl ValueSized for ValueNotFromInputOfTraitTypesNonGeneric {
                    type TypeSized = Self::Type;
                    crate::values::impl_value_sized_to_program_not_from_input! {}
                }
                impl ValueNotFromInputSized for ValueNotFromInputOfTraitTypesNonGeneric {
                    type TypeNonGenericSized = Self::TypeNonGeneric;
                    fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized<TypeNonGeneric = TraitTypesNonGeneric> {
                        match self {$(
                            Self::$TraitVariant(val) => {
                                let val = val.value_not_from_input_sized_to_program();
                                let ty = val.ty().into_token_stream2();
                                let expr = val.to_expr().into_token_stream2();
                                let serde = val.to_serde_expr().into_token_stream2();
                                ValueNotFromInputSizedToProgram { ty, expr, serde, _tng: core::marker::PhantomData }
                            },
                        )+}
                    }
                }
            }
        };
    };
    ({
        #[sized($TraitNameForSized:ident)]
        #[trait_bounds($($trait_bounds:tt)+)]
        #[limited_generate_variant($LimitedGenerateVariant:ident)]
        $vis:vis enum $TraitName:ident {$(
            $(#[$not_sized:ident])?
            $TraitVariant:ident($VariantType:ty)
        ),+ $(,)?}
    }) => {
        // sized
        define! { @filter_out_not_sized {
            #[trait_bounds($($trait_bounds)+)]
            #[trait_maybe_sized($TraitName)]
            #[limited_generate_variant($LimitedGenerateVariant)]
            $vis enum $TraitNameForSized
        } {$(
            $(#[$not_sized])?
            $TraitVariant($VariantType),
        )+} {}}
        // unsized
        define! {{
            #[trait_bounds(?Sized + ::cjson_fuzz_tests::TypeFromInput + $($trait_bounds)+)]
            #[trait_sized($TraitNameForSized)]
            #[limited_generate_variant($LimitedGenerateVariant)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(String)]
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
    #[limited_generate_variant(Int)]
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
    #[limited_generate_variant(EmptyArray)]
    pub(crate) enum ToJsonArrayByCopyIntoJson {
        EmptyArray(CJsonEmptyArray),
        Ref(TypeOfRef<ImplTrait<ToJsonArray>>),
    }
});

define!({
    #[trait_bounds(::cjson::ser::ToJsonByCopyIntoJson<JsonKind = ::cjson::ser::json_kinds::Object> + ::serde_core::Serialize)]
    #[limited_generate_variant(EmptyObject)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(ByCopy)]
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
    #[limited_generate_variant(Vec)]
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
    #[limited_generate_variant(Vec)]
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
    #[limited_generate_variant(Tuple2)]
    pub(crate) enum IntoJsonKeyColonValue {
        Tuple2(Tuple<(ImplTrait<IntoJsonString>, ImplTrait<IntoJson>)>),
    }
});
