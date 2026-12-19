use typed_quote::{IntoTokens, quote};

use crate::{
    program::ProgramContext,
    simple_enum::impl_mutate_for_simple_enum,
    types::{
        DynTokens, RefInnerType, Type, TypeInProgram, TypeNonGeneric, TypeNonGenericIntoType,
        TypeNonGenericSized, TypeSized, WrapInnerType as _,
    },
    utils::impl_many,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueOfArc, ValueOfBox, ValueOfRc, ValueOfRef, ValueSized, ValueTopLevelMaybeFromInput,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

use super::{TypeOfArc, TypeOfBox, TypeOfRc, TypeOfRef};

pub(crate) struct RefValueToProgram<T>(T);
pub(crate) struct BoxValueToProgram<T>(T);
pub(crate) struct RcValueToProgram<T>(T);
pub(crate) struct ArcValueToProgram<T>(T);

impl_many!({
    {
        {
            use RefValueToProgram as POINTER_VALUE_TO_PROGRAM;
            use TypeOfRef as POINTER_TYPE;
            use ValueOfRef as POINTER_VALUE;
            const WRAP_INNER_TYPE: RefInnerType = RefInnerType;
        }
        {
            use BoxValueToProgram as POINTER_VALUE_TO_PROGRAM;
            use TypeOfBox as POINTER_TYPE;
            use ValueOfBox as POINTER_VALUE;

            const WRAP_INNER_TYPE: DynTokens = &quote!(Box);
        }
        {
            use RcValueToProgram as POINTER_VALUE_TO_PROGRAM;
            use TypeOfRc as POINTER_TYPE;
            use ValueOfRc as POINTER_VALUE;

            const WRAP_INNER_TYPE: DynTokens = &quote!(::std::rc::Rc);
        }
        {
            use ArcValueToProgram as POINTER_VALUE_TO_PROGRAM;
            use TypeOfArc as POINTER_TYPE;
            use ValueOfArc as POINTER_VALUE;

            const WRAP_INNER_TYPE: DynTokens = &quote!(::std::sync::Arc);
        }
    }

    pub(crate) struct PointerTypeToProgram<T>(T);

    impl<T: TypeInProgram> TypeInProgram for PointerTypeToProgram<T> {
        type TypeNonGeneric = POINTER_TYPE<T::TypeNonGeneric>;
        fn to_ty(&self) -> impl IntoTokens {
            let ty_inner = self.0.to_ty();
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }
        fn generate_sample_inputs<'a, 'g>(
            &'a self,
            g: crate::program::GeneratingSampleInputs<'g>,
        ) -> mutatis::Result<super::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
            self.0
                .generate_sample_inputs(g)
                .map(|v| v.cast_with(::ref_cast::RefCast::ref_cast, POINTER_TYPE))
        }
    }

    impl<T: Type> Type for POINTER_TYPE<T> {
        type ValueMaybeFromInput =
            ValueTopLevelMaybeFromInput<POINTER_VALUE<T::ValueMaybeFromInput>>;

        type NonGeneric = POINTER_TYPE<T::NonGeneric>;
        type TypeToProgram<'a>
            = PointerTypeToProgram<T::TypeToProgram<'a>>
        where
            Self: 'a;
        fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
            PointerTypeToProgram(self.0.type_to_program(ctx))
        }
        impl_type_for_sized! {}
    }

    impl<T: Type> TypeSized for POINTER_TYPE<T> {
        type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
        type NonGenericSized = Self::NonGeneric;
    }

    impl<TS: TypeNonGenericIntoType<TT>, TT: Type<NonGeneric = TS>>
        TypeNonGenericIntoType<POINTER_TYPE<TT>> for POINTER_TYPE<TS>
    {
        fn type_non_generic_into_type(self) -> POINTER_TYPE<TT> {
            POINTER_TYPE(self.0.type_non_generic_into_type())
        }
    }

    impl<T: TypeNonGeneric> TypeNonGeneric for POINTER_TYPE<T> {
        type ValueNotFromInput = POINTER_VALUE<T::ValueNotFromInput>;
        fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
            PointerTypeToProgram(self.0.type_non_generic_to_program())
        }
        type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
    }

    impl<T: TypeNonGeneric> TypeNonGenericSized for POINTER_TYPE<T> {
        type ValueNotFromInputSized = Self::ValueNotFromInput;
    }

    impl<V: Value> Value for POINTER_VALUE<V> {
        type Type = POINTER_TYPE<V::Type>;
        fn ty(&self) -> Self::Type {
            POINTER_TYPE(self.0.ty())
        }

        fn arbitrary_value_of_type(
            ty: &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            V::arbitrary_value_of_type(&ty.0, u).map(POINTER_VALUE)
        }

        fn generate_value_of_type(
            ty: &Self::Type,
            limit: &mut crate::default_mutator::Limit,
            cx: &mut mutatis::Context,
        ) -> mutatis::Result<Self> {
            V::generate_value_of_type(&ty.0, limit, cx).map(POINTER_VALUE)
        }

        fn mutate_without_mutating_type(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
        ) -> mutatis::Result<()> {
            V::mutate_without_mutating_type(&mut self.0, limit, mutations)
        }

        impl_pointer_value_to_program! {'_, V}
    }

    impl<V: ValueInProgram> ValueInProgram for POINTER_VALUE_TO_PROGRAM<V> {
        fn ty(&self) -> impl IntoTokens {
            let ty_inner = self.0.ty();
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }
        crate::values::impl_to_expr_of_pointer! {}

        fn to_serde_expr(&self) -> impl IntoTokens {
            self.0.to_serde_expr()
        }

        fn to_serde_json_value_expr(&self) -> impl IntoTokens {
            self.0.to_serde_json_value_expr()
        }

        type TypeNonGeneric = POINTER_TYPE<V::TypeNonGeneric>;

        fn generate_sample_inputs(
            &self,
            POINTER_TYPE(ty): &Self::TypeNonGeneric,
            g: crate::program::GeneratingSampleInputs<'_>,
        ) -> mutatis::Result<()> {
            self.0.generate_sample_inputs(ty, g)
        }
    }

    impl<V: Value> ValueSized for POINTER_VALUE<V> {
        type TypeSized = Self::Type;
        fn value_sized_to_program<'a, 'b>(
            &'a self,
            PointerTypeToProgram(ty): &'a <Self::Type as Type>::TypeToProgram<'b>,
            ctx: ProgramContext<'_, '_>,
        ) -> impl use<'a, 'b, V> + ValueInProgramSized<TypeNonGeneric = <Self::Type as Type>::NonGeneric>
        {
            POINTER_VALUE_TO_PROGRAM(self.0.value_to_program(ty, ctx))
        }
    }

    impl<V: ValueNotFromInput> ValueNotFromInput for POINTER_VALUE<V> {
        type TypeNonGeneric = POINTER_TYPE<V::TypeNonGeneric>;
        fn is_unreachable(&self) -> bool {
            V::is_unreachable(&self.0)
        }

        impl_pointer_value_not_from_input_to_into_tokens! {}
    }

    impl<V: ValueNotFromInput> ValueNotFromInputSized for POINTER_VALUE<V> {
        type TypeNonGenericSized = Self::TypeNonGeneric;
        fn value_not_from_input_sized_to_program(
            &self,
        ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
            POINTER_VALUE_TO_PROGRAM(self.0.value_not_from_input_to_program())
        }
    }

    impl_mutate_for_simple_enum!({
        pub(crate) struct POINTER_VALUE { 0: V }
        impl_generics![V: Value];
        type_generics![V];
    });
});

impl<V: ValueInProgram> ValueInProgramSized for RefValueToProgram<V> {
    fn to_expr(&self) -> impl IntoTokens {
        self.0.to_expr_of_ref()
    }
}

impl<V: ValueInProgram> ValueInProgramSized for BoxValueToProgram<V> {
    fn to_expr(&self) -> impl IntoTokens {
        self.0.to_expr_of_box()
    }
}

impl<V: ValueInProgram> ValueInProgramSized for RcValueToProgram<V> {
    fn to_expr(&self) -> impl IntoTokens {
        self.0.to_expr_of_rc()
    }
}

impl<V: ValueInProgram> ValueInProgramSized for ArcValueToProgram<V> {
    fn to_expr(&self) -> impl IntoTokens {
        self.0.to_expr_of_arc()
    }
}
