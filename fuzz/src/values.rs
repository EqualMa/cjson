use std::marker::PhantomData;

use ::mutatis::DefaultMutate;
use arbitrary::Arbitrary;
use mutatis::{Generate, Mutate};
use proc_macro2::{Literal, TokenStream};
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    common_traits::CommonTraits,
    default_mutator::{DefaultMutateWithNoLimit, GenerateWithNoLimit, Limit, MutateWithNoLimit},
    program::{GeneratingSampleInputs, ProgramContext},
    simple_enum::impl_mutate_for_simple_enum,
    types::{
        CJsonEither, ExternEither, GeneratedGenericType, Type, TypeInProgram, TypeNonGeneric,
        TypeNonGenericIntoTypeWithInto, TypeNonGenericSized, TypeOfOption, TypeSized,
    },
    utils::impl_many,
    value_from_input::ValueFromInput,
};

pub(crate) use self::value_maybe_from_input::ValueTopLevelMaybeFromInput;

#[cfg(remove)]
pub(crate) mod value;

macro_rules! impl_to_expr_of_pointer {
    () => {
        fn to_expr_of_ref(&self) -> impl IntoTokens {
            let this = self.to_expr();
            ::typed_quote::quote!( &(#this) )
        }
        fn to_expr_of_box(&self) -> impl IntoTokens {
            let this = self.to_expr();
            ::typed_quote::quote!( Box::new(#this) )
        }
        fn to_expr_of_rc(&self) -> impl IntoTokens {
            let this = self.to_expr();
            ::typed_quote::quote!( ::std::rc::Rc::new(#this) )
        }
        fn to_expr_of_arc(&self) -> impl IntoTokens {
            let this = self.to_expr();
            ::typed_quote::quote!( ::std::sync::Arc::new(#this) )
        }
    };
}

macro_rules! impl_pointer_value_to_program {
    ($($captures:tt)*) => {
        fn value_to_program<'value_to_program_a, 'value_to_program_b>(
            &'value_to_program_a self,
            ty: &'value_to_program_a <Self::Type as crate::types::Type>::TypeToProgram<'value_to_program_b>,
            ctx: crate::program::ProgramContext<'_, '_>,
        ) -> impl use<'value_to_program_a, 'value_to_program_b, $($captures)*> + crate::values::ValueInProgram<
            TypeNonGeneric = <Self::Type as crate::types::Type>::NonGeneric
        > {
            self.value_sized_to_program(ty, ctx)
        }
    };
}

macro_rules! impl_value_sized_to_program_not_from_input {
    ($($captures:tt)*) => {
        fn value_sized_to_program<'value_to_program_a, 'value_to_program_b>(
            &'value_to_program_a self,
            _: &'value_to_program_a <Self::Type as crate::types::Type>::TypeToProgram<'value_to_program_b>,
            _: crate::program::ProgramContext<'_, '_>,
        ) -> impl use<'value_to_program_a, 'value_to_program_b, $($captures)*> + crate::values::ValueInProgramSized<
            TypeNonGeneric = <Self::TypeSized as crate::types::TypeSized>::NonGenericSized
        > {
            self.value_not_from_input_sized_to_program()
        }
    };
}

macro_rules! impl_pointer_value_not_from_input_to_into_tokens {
    () => {
        fn value_not_from_input_to_program(
            &self,
        ) -> impl crate::values::ValueInProgram<TypeNonGeneric = Self::TypeNonGeneric> {
            self.value_not_from_input_sized_to_program()
        }
    };
}

pub(crate) use {
    impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    impl_to_expr_of_pointer, impl_value_sized_to_program_not_from_input,
};

pub(crate) trait AsMutTypeContext<T> {
    fn as_mut_type_context(&mut self) -> &mut T;
}

impl AsMutTypeContext<()> for () {
    fn as_mut_type_context(&mut self) -> &mut () {
        self
    }
}

pub(crate) trait ValueInProgram {
    fn ty(&self) -> impl IntoTokens;

    fn to_expr_of_ref(&self) -> impl IntoTokens;
    fn to_expr_of_box(&self) -> impl IntoTokens;
    fn to_expr_of_rc(&self) -> impl IntoTokens;
    fn to_expr_of_arc(&self) -> impl IntoTokens;

    fn to_serde_expr(&self) -> impl IntoTokens;
    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        let val = self.to_serde_expr();
        quote!( ::serde_json::to_value(&(#val)).unwrap() )
    }

    type TypeNonGeneric;
    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()>;
}

pub(crate) trait ValueInProgramSized: ValueInProgram {
    fn to_expr(&self) -> impl IntoTokens;
}

impl<T: ?Sized + ValueInProgram> ValueInProgram for Box<T> {
    fn ty(&self) -> impl IntoTokens {
        T::ty(self)
    }

    fn to_expr_of_ref(&self) -> impl IntoTokens {
        T::to_expr_of_ref(self)
    }

    fn to_expr_of_box(&self) -> impl IntoTokens {
        T::to_expr_of_box(self)
    }

    fn to_expr_of_rc(&self) -> impl IntoTokens {
        T::to_expr_of_rc(self)
    }

    fn to_expr_of_arc(&self) -> impl IntoTokens {
        T::to_expr_of_arc(self)
    }

    fn to_serde_expr(&self) -> impl IntoTokens {
        T::to_serde_expr(self)
    }

    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        T::to_serde_json_value_expr(self)
    }

    type TypeNonGeneric = T::TypeNonGeneric;
    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        T::generate_sample_inputs(self, ty, g)
    }
}

impl<T: ?Sized + ValueInProgramSized> ValueInProgramSized for Box<T> {
    fn to_expr(&self) -> impl IntoTokens {
        T::to_expr(self)
    }
}

pub(crate) trait ErasedValueInProgram {
    fn erased_ty(&self) -> TokenStream;
    fn erased_to_expr_of_ref(&self) -> TokenStream;
    fn erased_to_expr_of_box(&self) -> TokenStream;
    fn erased_to_expr_of_rc(&self) -> TokenStream;
    fn erased_to_expr_of_arc(&self) -> TokenStream;
    fn erased_to_serde_expr(&self) -> TokenStream;
    fn erased_to_serde_json_value_expr(&self) -> TokenStream;
    type ErasedTypeNonGeneric;
    fn erased_generate_sample_inputs(
        &self,
        ty: &Self::ErasedTypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()>;
}

pub(crate) trait ErasedValueInProgramSized: ErasedValueInProgram {
    fn erased_to_expr(&self) -> TokenStream;
}

impl<T: ?Sized + ValueInProgram> ErasedValueInProgram for T {
    fn erased_ty(&self) -> TokenStream {
        T::ty(self).into_token_stream2()
    }

    fn erased_to_expr_of_ref(&self) -> TokenStream {
        T::to_expr_of_ref(self).into_token_stream2()
    }

    fn erased_to_expr_of_box(&self) -> TokenStream {
        T::to_expr_of_box(self).into_token_stream2()
    }

    fn erased_to_expr_of_rc(&self) -> TokenStream {
        T::to_expr_of_rc(self).into_token_stream2()
    }

    fn erased_to_expr_of_arc(&self) -> TokenStream {
        T::to_expr_of_arc(self).into_token_stream2()
    }

    fn erased_to_serde_expr(&self) -> TokenStream {
        T::to_serde_expr(self).into_token_stream2()
    }

    fn erased_to_serde_json_value_expr(&self) -> TokenStream {
        T::to_serde_json_value_expr(self).into_token_stream2()
    }

    type ErasedTypeNonGeneric = T::TypeNonGeneric;
    fn erased_generate_sample_inputs(
        &self,
        ty: &Self::ErasedTypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        T::generate_sample_inputs(self, ty, g)
    }
}

impl<T: ?Sized + ValueInProgramSized> ErasedValueInProgramSized for T {
    fn erased_to_expr(&self) -> TokenStream {
        T::to_expr(self).into_token_stream2()
    }
}

impl_many!({
    {
        {
            type VIP<'a, TNG> = dyn 'a + ErasedValueInProgram<ErasedTypeNonGeneric = TNG>;
            type VIPSized<'a, TNG> = dyn 'a + ErasedValueInProgramSized<ErasedTypeNonGeneric = TNG>;
        }
    }

    impl_many!({
        {
            {
                use VIP as THIS;
            }
            {
                use VIPSized as THIS;
            }
        }

        impl<TNG> ValueInProgram for THIS<'_, TNG> {
            fn ty(&self) -> impl IntoTokens {
                Self::erased_ty(self)
            }

            fn to_expr_of_ref(&self) -> impl IntoTokens {
                Self::erased_to_expr_of_ref(self)
            }

            fn to_expr_of_box(&self) -> impl IntoTokens {
                Self::erased_to_expr_of_box(self)
            }

            fn to_expr_of_rc(&self) -> impl IntoTokens {
                Self::erased_to_expr_of_rc(self)
            }

            fn to_expr_of_arc(&self) -> impl IntoTokens {
                Self::erased_to_expr_of_arc(self)
            }

            fn to_serde_expr(&self) -> impl IntoTokens {
                Self::erased_to_serde_expr(self)
            }

            fn to_serde_json_value_expr(&self) -> impl IntoTokens {
                Self::erased_to_serde_json_value_expr(self)
            }

            type TypeNonGeneric = TNG;

            fn generate_sample_inputs(
                &self,
                ty: &Self::TypeNonGeneric,
                g: GeneratingSampleInputs<'_>,
            ) -> mutatis::Result<()> {
                Self::erased_generate_sample_inputs(self, ty, g)
            }
        }
    });

    impl<TNG> ValueInProgramSized for VIPSized<'_, TNG> {
        fn to_expr(&self) -> impl IntoTokens {
            Self::erased_to_expr(self)
        }
    }
});

pub(crate) trait Value:
    'static
    + CommonTraits
    + crate::default_mutator::DefaultMutateWithLimit
    + ::borsh::BorshSerialize
    + ::borsh::BorshDeserialize
{
    type Type: Type;

    fn ty(&self) -> Self::Type;

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self>;

    fn generate_value_of_type(
        ty: &Self::Type,
        limit: &mut Limit,
        cx: &mut ::mutatis::Context,
    ) -> ::mutatis::Result<Self>;

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut Limit,
        mutations: &mut ::mutatis::Candidates<'_>,
    ) -> ::mutatis::Result<()>;

    fn value_to_program<'a, 'b>(
        &'a self,
        // TODO: currently the returned value cannot borrow from ty
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, Self> + ValueInProgram<TypeNonGeneric = <Self::Type as Type>::NonGeneric>;
}

pub(crate) trait ValueSized: Value<Type = Self::TypeSized> {
    type TypeSized: TypeSized;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, Self>
    + ValueInProgramSized<TypeNonGeneric = <Self::TypeSized as TypeSized>::NonGenericSized>;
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
    fn value_not_from_input_to_program(
        &self,
    ) -> impl ValueInProgram<TypeNonGeneric = Self::TypeNonGeneric>;
}

pub(crate) trait ValueNotFromInputSized:
    Value<Type = Self::TypeNonGenericSized>
    + ValueSized<TypeSized = Self::TypeNonGenericSized>
    + ValueNotFromInput<TypeNonGeneric = Self::TypeNonGenericSized>
{
    type TypeNonGenericSized: TypeNonGenericSized;
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized>;
}

pub(crate) struct ValueNotFromInputSizedToProgram<
    TY: ToTokens,
    T: ToTokens,
    TSerde: ValueNotFromInputSizedToProgramToTokens,
    TNG,
> {
    pub ty: TY,
    pub expr: T,
    pub serde: TSerde,
    pub _tng: PhantomData<TNG>,
}

impl<TY: ToTokens, T: ToTokens, TNG> ValueNotFromInputSizedToProgram<TY, T, SameAsExpr, TNG> {
    pub(crate) fn new(ty: TY, expr: T) -> Self {
        Self {
            ty,
            expr,
            serde: SameAsExpr {},
            _tng: PhantomData,
        }
    }
}

pub(crate) trait ValueNotFromInputSizedToProgramToTokens {
    fn value_not_from_input_sized_to_program_to_tokens(
        &self,
        expr: &impl ToTokens,
    ) -> impl IntoTokens;
}

impl<T: ToTokens> ValueNotFromInputSizedToProgramToTokens for T {
    fn value_not_from_input_sized_to_program_to_tokens(
        &self,
        _expr: &impl ToTokens,
    ) -> impl IntoTokens {
        self
    }
}

pub(crate) struct SameAsExpr {}

impl ValueNotFromInputSizedToProgramToTokens for SameAsExpr {
    fn value_not_from_input_sized_to_program_to_tokens(
        &self,
        expr: &impl ToTokens,
    ) -> impl IntoTokens {
        expr
    }
}

impl<TY: ToTokens, T: ToTokens, TSerde: ValueNotFromInputSizedToProgramToTokens, TNG> ValueInProgram
    for ValueNotFromInputSizedToProgram<TY, T, TSerde, TNG>
{
    fn ty(&self) -> impl IntoTokens {
        &self.ty
    }

    impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        self.serde
            .value_not_from_input_sized_to_program_to_tokens(&self.expr)
    }

    type TypeNonGeneric = TNG;

    fn generate_sample_inputs(
        &self,
        _: &Self::TypeNonGeneric,
        _: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        Ok(())
    }
}

impl<TY: ToTokens, T: ToTokens, TSerde: ValueNotFromInputSizedToProgramToTokens, TNG>
    ValueInProgramSized for ValueNotFromInputSizedToProgram<TY, T, TSerde, TNG>
{
    fn to_expr(&self) -> impl IntoTokens {
        &self.expr
    }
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

// TODO: deserialize with validation
#[derive(Debug, Clone, Copy, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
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
    pub(crate) struct TypeOfFiniteFloat;

    impl MutateWithNoLimit for TypeOfFiniteFloatMutator {}
    impl GenerateWithNoLimit for TypeOfFiniteFloatMutator {}
    impl DefaultMutateWithNoLimit for TypeOfFiniteFloat {}

    impl MutateWithNoLimit for FiniteFloatDefaultMutator {}
    impl GenerateWithNoLimit for FiniteFloatDefaultMutator {}
    impl DefaultMutateWithNoLimit for Finite<F> {}

    type TS = &'static dyn ToTokens;

    impl TypeOfFiniteFloat {
        const TS: TS = &{
            let ty = ty!();
            quote!( ::cjson::values::Finite<#ty> )
        };
        fn to_ts(&self) -> TS {
            Self::TS
        }
    }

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

        fn generate_value_of_type(
            TypeOfFiniteFloat {}: &Self::Type,
            _: &mut Limit,
            cx: &mut mutatis::Context,
        ) -> mutatis::Result<Self> {
            FiniteFloatDefaultMutator.generate(cx)
        }

        fn mutate_without_mutating_type(
            &mut self,
            _: &mut Limit,
            mutations: &mut mutatis::Candidates<'_>,
        ) -> mutatis::Result<()> {
            FiniteFloatDefaultMutator.mutate(mutations, self)
        }

        impl_pointer_value_to_program! {}
    }

    impl ValueSized for Finite<F> {
        type TypeSized = Self::Type;
        impl_value_sized_to_program_not_from_input! {}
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
        fn value_not_from_input_sized_to_program(
            &self,
        ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
            let float = make_literal(self.0);
            let new_method = finite_new_method!();
            let ts = quote!( ::cjson::values::Finite::#new_method(#float).unwrap() );
            ValueNotFromInputSizedToProgram::new(TypeOfFiniteFloat.to_ts(), ts)
        }
    }

    impl Type for TypeOfFiniteFloat {
        type TypeToProgram<'a>
            = crate::types::TypeNonGenericToProgramFn<'a, Self, TS>
        where
            Self: 'a;
        crate::types::impl_type_for_non_generic! {}
        crate::types::impl_type_for_sized! {}
    }

    impl TypeNonGenericIntoTypeWithInto for TypeOfFiniteFloat {}

    impl TypeNonGeneric for TypeOfFiniteFloat {
        type ValueNotFromInput = Finite<F>;
        fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
            crate::types::TypeNonGenericToProgram(self, TypeOfFiniteFloat::to_ts)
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

mod value_maybe_from_input;

mod impl_bool;

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
pub(crate) struct ValueOfStr(String);

mod impl_str;

#[derive(
    Debug,
    Clone,
    Copy,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfBox<V: Value>(pub V);

#[derive(
    Debug,
    Clone,
    Copy,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfRc<V: Value>(pub V);

#[derive(
    Debug,
    Clone,
    Copy,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfArc<V: Value>(pub V);

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) struct ValueOfCJsonEither<V: ValueSized> {
    pub(crate) ty_other: <V as Value>::Type,
    pub(crate) val: V,
    pub(crate) is_a: bool,
}

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) struct ValueOfExternEither<V: ValueSized> {
    pub(crate) ty_other: <V as Value>::Type,
    pub(crate) val: V,
    pub(crate) is_a: bool,
}

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: ValueSized")]
pub(crate) enum ValueOfOption<V: ValueSized> {
    Some(V),
    None { ty_some: <V as Value>::Type },
}

impl_mutate_for_simple_enum!({
    pub(crate) enum ValueOfOption {
        Some(V),
        None { ty_some: <V as Value>::Type },
    }
    impl_generics![V: ValueSized];
    type_generics![V];
});

mod option;

#[derive(
    Debug,
    Clone,
    Copy,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: Value")]
pub(crate) struct ValueOfRef<V: Value>(pub V);

pub(crate) fn cannot_initiate(msg: &str) -> typed_quote::Never {
    panic!("cannot initiate {msg}")
}
