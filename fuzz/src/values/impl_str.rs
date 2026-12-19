use arbitrary::Arbitrary;
use mutatis::{Generate, Mutate};
use proc_macro2::{Literal, TokenStream};
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    default_mutator::{DefaultMutateWithNoLimit, GenerateWithNoLimit, MutateWithNoLimit},
    program::ProgramContext,
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized,
        TypeNonGenericToProgram, TypeNonGenericToProgramFn, TypeOfStr, TypeOfString, TypeSized,
    },
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized,
    },
};

use super::{ValueOfStr, ValueOfStrMutator};

impl MutateWithNoLimit for ValueOfStrMutator {}
impl GenerateWithNoLimit for ValueOfStrMutator {}
impl DefaultMutateWithNoLimit for ValueOfStr {}

impl<C> MutateWithNoLimit for ::mutatis::mutators::StringMutator<C> {}
impl<C> GenerateWithNoLimit for ::mutatis::mutators::StringMutator<C> {}
impl DefaultMutateWithNoLimit for String {}

type TS = typed_quote::tokens::Ident<'static>;

impl TypeOfStr {
    fn to_ts(&self) -> TS {
        quote!(str).as_ident()
    }
}

impl TypeOfString {
    fn to_ts(&self) -> TS {
        quote!(String).as_ident()
    }
}

pub(crate) struct ValueOfStrToProgram<'a>(&'a str);

impl<'a> ValueInProgram for ValueOfStrToProgram<'a> {
    fn ty(&self) -> impl IntoTokens {
        TypeOfStr.to_ts()
    }
    fn to_expr_of_ref(&self) -> impl IntoTokens {
        Literal::string(self.0)
    }

    fn to_expr_of_box(&self) -> impl IntoTokens {
        let ref_this = self.to_expr_of_ref();
        quote!(::std::rc::Rc::<str>::from(#ref_this))
    }

    fn to_expr_of_rc(&self) -> impl IntoTokens {
        let ref_this = self.to_expr_of_ref();
        quote!(::std::rc::Rc::<str>::from(#ref_this))
    }

    fn to_expr_of_arc(&self) -> impl IntoTokens {
        let ref_this = self.to_expr_of_ref();
        quote!(::std::sync::Arc::<str>::from(#ref_this))
    }

    fn to_serde_expr(&self) -> impl IntoTokens {
        self.to_expr_of_ref()
    }

    type TypeNonGeneric = TypeOfStr;
    fn generate_sample_inputs(
        &self,
        TypeOfStr: &Self::TypeNonGeneric,
        _: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        Ok(())
    }
}

impl Value for ValueOfStr {
    type Type = TypeOfStr;

    fn ty(&self) -> Self::Type {
        TypeOfStr
    }

    fn arbitrary_value_of_type(
        TypeOfStr {}: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        u.arbitrary()
    }

    fn generate_value_of_type(
        ty: &Self::Type,
        _: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        <Self as mutatis::DefaultMutate>::DefaultMutate::default().generate(cx)
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        <Self as mutatis::DefaultMutate>::DefaultMutate::default().mutate(mutations, self)
    }

    fn value_to_program<'a, 'b>(
        &'a self,
        _: &'a <Self::Type as Type>::TypeToProgram<'b>,
        _: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b> + ValueInProgram<TypeNonGeneric = Self::Type> {
        self.value_not_from_input_to_program()
    }
}

impl ValueNotFromInput for ValueOfStr {
    type TypeNonGeneric = TypeOfStr;

    fn is_unreachable(&self) -> bool {
        false
    }

    fn value_not_from_input_to_program(
        &self,
    ) -> impl ValueInProgram<TypeNonGeneric = Self::TypeNonGeneric> {
        ValueOfStrToProgram(&self.0)
    }
}

impl Type for TypeOfStr {
    type TypeToProgram<'a>
        = TypeNonGenericToProgramFn<'a, Self, TS>
    where
        Self: 'a;
    crate::types::impl_type_for_non_generic! {}

    type TopLevelInputType = crate::types::TypeOfRef<TypeOfStr>;
    fn type_from_top_level_input(
        crate::types::TypeOfRef(self::TypeOfStr): &Self::TopLevelInputType,
    ) -> Self {
        TypeOfStr
    }
    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
        let Self = self;
        crate::types::TypeOfRef(TypeOfStr)
    }
}

impl TypeNonGenericIntoTypeWithInto for TypeOfStr {}

impl TypeNonGeneric for TypeOfStr {
    type ValueNotFromInput = ValueOfStr;
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        TypeNonGenericToProgram(self, Self::to_ts)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

pub(crate) struct StringToProgram<'a>(&'a str);

impl ValueInProgram for StringToProgram<'_> {
    fn ty(&self) -> impl IntoTokens {
        TypeOfString.to_ts()
    }

    impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        Literal::string(self.0)
    }

    type TypeNonGeneric = TypeOfString;

    fn generate_sample_inputs(
        &self,
        TypeOfString: &Self::TypeNonGeneric,
        _: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        #[cfg(trace_fuzz_mutate)]
        eprintln!("StringToProgram::generate_sample_inputs");
        Ok(())
    }
}

impl ValueInProgramSized for StringToProgram<'_> {
    fn to_expr(&self) -> impl IntoTokens {
        let s = Literal::string(self.0);
        quote!( String::from(#s) )
    }
}

impl Value for String {
    type Type = TypeOfString;

    fn ty(&self) -> Self::Type {
        TypeOfString
    }

    fn arbitrary_value_of_type(
        TypeOfString {}: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Self::arbitrary(u)
    }

    fn generate_value_of_type(
        TypeOfString {}: &Self::Type,
        _: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        <Self as mutatis::DefaultMutate>::DefaultMutate::default().generate(cx)
    }

    fn mutate_without_mutating_type(
        &mut self,
        _: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        <Self as mutatis::DefaultMutate>::DefaultMutate::default().mutate(mutations, self)
    }

    impl_pointer_value_to_program! {'_}
}

impl ValueSized for String {
    type TypeSized = TypeOfString;
    crate::values::impl_value_sized_to_program_not_from_input! {}
}

impl ValueNotFromInput for String {
    type TypeNonGeneric = TypeOfString;
    fn is_unreachable(&self) -> bool {
        false
    }

    impl_pointer_value_not_from_input_to_into_tokens! {}
}

impl ValueNotFromInputSized for String {
    type TypeNonGenericSized = TypeOfString;
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
        StringToProgram(self)
    }
}

impl TypeNonGeneric for TypeOfString {
    type ValueNotFromInput = String;
    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        TypeNonGenericToProgram(self, Self::to_ts)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl TypeNonGenericSized for TypeOfString {
    type ValueNotFromInputSized = String;
}

impl Type for TypeOfString {
    type TypeToProgram<'a>
        = TypeNonGenericToProgramFn<'a, Self, TS>
    where
        Self: 'a;
    crate::types::impl_type_for_non_generic! {}
    crate::types::impl_type_for_sized! {}
}

impl TypeSized for TypeOfString {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl TypeNonGenericIntoTypeWithInto for TypeOfString {}
