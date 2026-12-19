use arbitrary::Arbitrary;
use proc_macro2::Ident;
use ref_cast::RefCast;
use typed_quote::{IntoTokens, quote};

use crate::{
    generic_type::{
        DefineBounds, DefineSizedBounds, GenericType, GenericTypeToProgram, InputTypesOfGeneric,
        InputTypesOfGenericToProgram,
    },
    never_type::{DefineNeverType, NeverType},
    program::{DefinedArgument, GeneratingSampleInputs, ProgramContext},
    simple_enum::impl_mutate_for_simple_enum,
    types::{Type, TypeInProgram, TypeNonGeneric, TypeSized},
    values::{Value, ValueInProgram, ValueInProgramSized, ValueSized, impl_to_expr_of_pointer},
};

pub(crate) trait TypeOfValueFromInput {}

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "T: TypeSized")]
pub(crate) struct ValueFromInput<T: TypeSized> {
    ty: T,
}

impl<T: TypeSized> ValueFromInput<T> {
    pub(crate) fn new(ty: T) -> ValueFromInput<T> {
        Self { ty }
    }

    pub(crate) fn as_type(&self) -> &T {
        &self.ty
    }
}

pub(crate) struct ValueFromInputToProgram<
    'a,
    T: TypeSized,
    TY: TypeInProgram<TypeNonGeneric = T::NonGenericSized>,
> {
    value: &'a ValueFromInput<T>,
    ty: &'a TY,
    arg: DefinedArgument,
}

impl<T: TypeSized, TY: TypeInProgram<TypeNonGeneric = T::NonGenericSized>> ValueInProgram
    for ValueFromInputToProgram<'_, T, TY>
{
    fn ty(&self) -> impl IntoTokens {
        self.ty.to_ty()
    }

    impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        let arg = self.arg.name();
        quote!( &#arg )
    }

    type TypeNonGeneric = T::NonGenericSized;

    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        mut g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        g.generate_sample_argument(self.arg.index(), ty)
    }
}

impl<T: TypeSized, TY: TypeInProgram<TypeNonGeneric = T::NonGenericSized>> ValueInProgramSized
    for ValueFromInputToProgram<'_, T, TY>
{
    fn to_expr(&self) -> impl IntoTokens {
        self.arg.name()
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

    fn generate_value_of_type(
        ty: &Self::Type,
        _: &mut crate::default_mutator::Limit,
        _: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Ok(Self::new(ty.clone()))
    }

    fn mutate_without_mutating_type(
        &mut self,
        _: &mut crate::default_mutator::Limit,
        _: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        Ok(())
    }

    crate::values::impl_pointer_value_to_program! {'_, T}
}

impl<T: TypeSized> ValueSized for ValueFromInput<T> {
    type TypeSized = T;

    fn value_sized_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, T>
    + ValueInProgramSized<TypeNonGeneric = <Self::TypeSized as TypeSized>::NonGenericSized> {
        let arg = ctx.define_arg(ty.to_ty().into_token_stream2());
        ValueFromInputToProgram {
            value: self,
            ty,
            arg,
        }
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

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::mutatis::Mutate,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "B: DefineSizedBounds")]
pub(crate) struct ValueFromInputOfTrait<B: DefineSizedBounds> {
    #[borsh(bound(serialize = "", deserialize = ""))]
    ty: GenericType<B>,
}

pub(crate) struct ValueFromInputOfTraitToProgram<'a, B: DefineSizedBounds> {
    ty: &'a GenericTypeToProgram<B>,
    arg: DefinedArgument,
}

impl<B: DefineSizedBounds> ValueInProgram for ValueFromInputOfTraitToProgram<'_, B> {
    fn ty(&self) -> impl IntoTokens {
        self.ty.to_ty()
    }

    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        let arg = self.arg.name();
        quote!( &#arg )
    }

    type TypeNonGeneric = B::ConcreteTypes;

    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        g.generate_sample_argument(self.arg.index(), ty)
    }
}

impl<B: DefineSizedBounds> ValueInProgramSized for ValueFromInputOfTraitToProgram<'_, B> {
    fn to_expr(&self) -> impl IntoTokens {
        self.arg.name()
    }
}

impl<B: DefineSizedBounds> ValueFromInputOfTrait<B> {
    pub(crate) fn new(ty: GenericType<B>) -> Self {
        Self { ty }
    }

    pub(crate) fn ty(&self) -> &GenericType<B> {
        &self.ty
    }

    pub(crate) fn to_program<'a>(
        &'a self,
        ty: &'a GenericTypeToProgram<B>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> ValueFromInputOfTraitToProgram<'a, B> {
        let arg = ctx.define_arg(ty.to_ty().into_token_stream2());
        ValueFromInputOfTraitToProgram { ty, arg }
    }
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
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct ValueFromInputOfTraitMaybeSized<B: DefineBounds> {
    #[borsh(bound(serialize = "", deserialize = ""))]
    ty: GenericType<B>,
}

pub(crate) struct ValueFromInputOfTraitMaybeSizedToProgram<'a, B: DefineBounds> {
    ty: &'a GenericTypeToProgram<B>,
    arg: DefinedArgument,
}

impl<B: DefineBounds> ValueInProgram for ValueFromInputOfTraitMaybeSizedToProgram<'_, B> {
    fn ty(&self) -> impl IntoTokens {
        self.ty.to_ty()
    }

    fn to_expr_of_ref(&self) -> impl IntoTokens {
        let tp = self.ty.to_ty();
        let arg = self.arg.name();
        quote!( ::std::borrow::Borrow::<#tp>::borrow(&#arg) )
    }

    fn to_expr_of_box(&self) -> impl IntoTokens {
        let tp = self.ty.to_ty();
        let arg = self.arg.name();
        quote!( ::std::convert::Into::<::std::boxed::Box<#tp>>::into(#arg) )
    }

    fn to_expr_of_rc(&self) -> impl IntoTokens {
        let tp = self.ty.to_ty();
        let arg = self.arg.name();
        quote!( ::std::convert::Into::<::std::rc::Rc<#tp>>::into(#arg) )
    }

    fn to_expr_of_arc(&self) -> impl IntoTokens {
        let tp = self.ty.to_ty();
        let arg = self.arg.name();
        quote!( ::std::convert::Into::<::std::sync::Arc<#tp>>::into(#arg) )
    }

    fn to_serde_expr(&self) -> impl IntoTokens {
        let arg = self.arg.name();
        quote!( &#arg )
    }

    type TypeNonGeneric = B::ConcreteTypes;
    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        mut g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        let ty = <B::ConcreteTypes as Type>::type_into_top_level_input(ty);
        g.generate_sample_argument(self.arg.index(), &ty)
    }
}

impl<B: DefineBounds> ValueFromInputOfTraitMaybeSized<B> {
    pub(crate) fn new(ty: GenericType<B>) -> Self {
        Self { ty }
    }

    pub(crate) fn ty(&self) -> &GenericType<B> {
        &self.ty
    }

    pub(crate) fn to_program<'a>(
        &'a self,
        ty: &'a GenericTypeToProgram<B>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> ValueFromInputOfTraitMaybeSizedToProgram<'a, B> {
        let arg = ctx.define_arg(ty.to_ty().into_token_stream2());
        ValueFromInputOfTraitMaybeSizedToProgram { ty, arg }
    }
}

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "T: DefineNeverType")]
pub(crate) struct NeverValueFromInput<T: DefineNeverType> {
    ty: T,
}

impl<T: DefineNeverType> NeverValueFromInput<T> {
    pub(crate) fn new(ty: T) -> Self {
        Self { ty }
    }
}

pub(crate) struct NeverValueFromInputToProgram<'a, T: DefineNeverType> {
    arg: DefinedArgument,
    define_never_type: &'a T,
}

impl<T: DefineNeverType> ValueInProgram for NeverValueFromInputToProgram<'_, T> {
    fn ty(&self) -> impl IntoTokens {
        self.define_never_type.ty()
    }

    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        let arg = self.arg.name();
        quote!( &#arg )
    }

    type TypeNonGeneric = NeverType<T>;

    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        g.generate_sample_argument_impl::<crate::never_type::PanicAsNever<T>>(self.arg.index(), ty)
    }
}

impl<T: DefineNeverType> ValueInProgramSized for NeverValueFromInputToProgram<'_, T> {
    fn to_expr(&self) -> impl IntoTokens {
        self.arg.name()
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

    fn generate_value_of_type(
        NeverType(ty): &Self::Type,
        _: &mut crate::default_mutator::Limit,
        _: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        Ok(Self::new(ty.clone()))
    }

    fn mutate_without_mutating_type(
        &mut self,
        _: &mut crate::default_mutator::Limit,
        _: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        Ok(())
    }

    crate::values::impl_pointer_value_to_program! {'_, T}
}

impl<T: DefineNeverType> ValueSized for NeverValueFromInput<T> {
    type TypeSized = NeverType<T>;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        _: &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, T> + ValueInProgramSized<TypeNonGeneric = Self::TypeSized> {
        let arg = ctx.define_arg(self.ty.ty().into_token_stream2());
        NeverValueFromInputToProgram {
            arg,
            define_never_type: &self.ty,
        }
    }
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
#[arbitrary(bound = "B: DefineBounds")]
pub(crate) struct ValueFromInputOfTraitInputTypes<B: DefineBounds> {
    #[borsh(bound(serialize = "", deserialize = ""))]
    ty: InputTypesOfGeneric<B>,
}
pub(crate) struct ValueFromInputOfTraitInputTypesToProgram<'a, B: DefineBounds> {
    ty: &'a InputTypesOfGenericToProgram<B>,
    arg: DefinedArgument,
}

impl<B: DefineBounds> ValueInProgram for ValueFromInputOfTraitInputTypesToProgram<'_, B> {
    fn ty(&self) -> impl IntoTokens {
        self.ty.to_ty()
    }

    crate::values::impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        let arg = self.arg.name();
        quote!( &#arg )
    }

    type TypeNonGeneric = <B::ConcreteTypes as TypeNonGeneric>::TopLevelInputTypeNonGeneric;

    fn generate_sample_inputs(
        &self,
        ty: &Self::TypeNonGeneric,
        g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        g.generate_sample_argument(self.arg.index(), ty)
    }
}

impl<B: DefineBounds> ValueInProgramSized for ValueFromInputOfTraitInputTypesToProgram<'_, B> {
    fn to_expr(&self) -> impl IntoTokens {
        self.arg.name()
    }
}

impl<B: DefineBounds> ValueFromInputOfTraitInputTypes<B> {
    pub(crate) fn new(ty: InputTypesOfGeneric<B>) -> Self {
        Self { ty }
    }
    pub(crate) fn ty(&self) -> &InputTypesOfGeneric<B> {
        &self.ty
    }

    pub(crate) fn to_program<'a>(
        &'a self,
        ty: &'a InputTypesOfGenericToProgram<B>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> ValueFromInputOfTraitInputTypesToProgram<'a, B> {
        let arg = ctx.define_arg(ty.to_ty().into_token_stream2());
        ValueFromInputOfTraitInputTypesToProgram { ty, arg }
    }
}

const _: () = {
    use crate::default_mutator::{
        DefaultMutateWithNoLimit, GenerateWithNoLimit, MutateWithNoLimit,
    };

    impl_mutate_for_simple_enum!({
        pub(crate) struct ValueFromInput {
            ty: T,
        }
        impl_generics![T: TypeSized];
        type_generics![T];
    });

    impl_mutate_for_simple_enum!({
        pub(crate) struct NeverValueFromInput {
            ty: T,
        }
        impl_generics![T: DefineNeverType];
        type_generics![T];
    });

    impl<B: DefineSizedBounds> MutateWithNoLimit for ValueFromInputOfTraitMutator<B> {}
    impl<B: DefineSizedBounds> GenerateWithNoLimit for ValueFromInputOfTraitMutator<B> {}
    impl<B: DefineSizedBounds> DefaultMutateWithNoLimit for ValueFromInputOfTrait<B> {}

    impl<B: DefineBounds> MutateWithNoLimit for ValueFromInputOfTraitMaybeSizedMutator<B> {}
    impl<B: DefineBounds> GenerateWithNoLimit for ValueFromInputOfTraitMaybeSizedMutator<B> {}
    impl<B: DefineBounds> DefaultMutateWithNoLimit for ValueFromInputOfTraitMaybeSized<B> {}

    impl<B: DefineBounds> MutateWithNoLimit for ValueFromInputOfTraitInputTypesMutator<B> {}
    impl<B: DefineBounds> GenerateWithNoLimit for ValueFromInputOfTraitInputTypesMutator<B> {}
    impl<B: DefineBounds> DefaultMutateWithNoLimit for ValueFromInputOfTraitInputTypes<B> {}
};
