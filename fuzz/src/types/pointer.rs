use typed_quote::{IntoTokens, quote};

use crate::{
    program::ProgramContext,
    types::{
        DynTokens, RefInnerType, Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized,
        TypeSized, WrapInnerType as _,
    },
    utils::impl_many,
    values::{
        Value, ValueNotFromInput, ValueNotFromInputSized, ValueOfArc, ValueOfBox, ValueOfRc,
        ValueOfRef, ValueSized, ValueTopLevelMaybeFromInput,
        impl_pointer_value_not_from_input_to_into_tokens, impl_pointer_value_to_program,
    },
};

use super::{TypeOfArc, TypeOfBox, TypeOfRc, TypeOfRef};

impl_many!({
    {
        {
            use TypeOfRef as POINTER_TYPE;
            use ValueOfRef as POINTER_VALUE;
            const WRAP_INNER_TYPE: RefInnerType = RefInnerType;
        }
        {
            use TypeOfBox as POINTER_TYPE;
            use ValueOfBox as POINTER_VALUE;
            const WRAP_INNER_TYPE: DynTokens = &quote!(Box);

            fn pointer_value_to_program<'a, V: Value>(
                val: &'a V,
                ctx: &mut ProgramContext,
            ) -> impl use<'a, V> + IntoTokens {
                val.box_value_to_program(ctx)
            }
        }
        {
            use TypeOfRc as POINTER_TYPE;
            use ValueOfRc as POINTER_VALUE;
            const WRAP_INNER_TYPE: DynTokens = &quote!(::std::rc::Rc);

            fn pointer_value_to_program<'a, V: Value>(
                val: &'a V,
                ctx: &mut ProgramContext,
            ) -> impl use<'a, V> + IntoTokens {
                val.rc_value_to_program(ctx)
            }
        }
        {
            use TypeOfArc as POINTER_TYPE;
            use ValueOfArc as POINTER_VALUE;
            const WRAP_INNER_TYPE: DynTokens = &quote!(::std::sync::Arc);

            fn pointer_value_to_program<'a, V: Value>(
                val: &'a V,
                ctx: &mut ProgramContext,
            ) -> impl use<'a, V> + IntoTokens {
                val.arc_value_to_program(ctx)
            }
        }
    }

    impl<T: Type> Type for POINTER_TYPE<T> {
        type ValueMaybeFromInput =
            ValueTopLevelMaybeFromInput<POINTER_VALUE<T::ValueMaybeFromInput>>;

        type NonGeneric = POINTER_TYPE<T::NonGeneric>;
        fn type_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, T> + IntoTokens {
            let ty_inner = self.0.type_to_program(ctx);
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
        }
        fn get_concrete_type_in<'a>(
            &'a self,
            cts: &'a crate::program::ConcreteTypes,
        ) -> std::borrow::Cow<'a, Self::NonGeneric> {
            std::borrow::Cow::Owned(POINTER_TYPE(self.0.get_concrete_type_in(cts).into_owned()))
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
        fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
            let ty_inner = self.0.type_non_generic_to_into_tokens();
            WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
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
        fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
            self.0.value_to_serde(ctx)
        }

        impl_pointer_value_to_program! {'_, V}
    }

    impl<V: ValueNotFromInput> ValueNotFromInput for POINTER_VALUE<V> {
        type TypeNonGeneric = POINTER_TYPE<V::TypeNonGeneric>;
        fn is_unreachable(&self) -> bool {
            V::is_unreachable(&self.0)
        }

        impl_pointer_value_not_from_input_to_into_tokens! {}
    }
});

impl<V: Value> ValueSized for ValueOfRef<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.0.ref_value_to_program(ctx)
    }
}

impl<V: Value> ValueSized for ValueOfBox<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.0.box_value_to_program(ctx)
    }
}

impl<V: Value> ValueSized for ValueOfRc<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.0.rc_value_to_program(ctx)
    }
}

impl<V: Value> ValueSized for ValueOfArc<V> {
    type TypeSized = Self::Type;
    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.0.arc_value_to_program(ctx)
    }
}

impl<V: ValueNotFromInput> ValueNotFromInputSized for ValueOfRef<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.ref_value_not_from_input_to_into_tokens()
    }
}

impl<V: ValueNotFromInput> ValueNotFromInputSized for ValueOfBox<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.box_value_not_from_input_to_into_tokens()
    }
}

impl<V: ValueNotFromInput> ValueNotFromInputSized for ValueOfRc<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.rc_value_not_from_input_to_into_tokens()
    }
}

impl<V: ValueNotFromInput> ValueNotFromInputSized for ValueOfArc<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        self.0.arc_value_not_from_input_to_into_tokens()
    }
}
