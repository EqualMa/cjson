use std::ops::Deref;

use typed_quote::IntoTokens;

use crate::{
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType, TypeNonGenericSized, TypeSized},
    values::{Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

use super::Boxed;

impl<T> Boxed<T> {
    pub(crate) fn new(x: T) -> Self {
        Boxed(Box::new(x))
    }
}

impl<T> Deref for Boxed<T> {
    type Target = Box<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Type> Type for Boxed<T> {
    // We Box everything for simplicity which might not be necessary
    type NonGeneric = Boxed<T::NonGeneric>;
    type ValueMaybeFromInput = Boxed<T::ValueMaybeFromInput>;

    fn type_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::type_to_program(self, ctx)
    }

    fn get_concrete_type_in<'a>(
        &'a self,
        cts: &'a crate::program::ConcreteTypes,
    ) -> std::borrow::Cow<'a, Self::NonGeneric> {
        std::borrow::Cow::Owned(Boxed::new(T::get_concrete_type_in(self, cts).into_owned()))
    }

    type TopLevelInputType = Boxed<T::TopLevelInputType>;
    fn type_from_top_level_input(ty: &Self::TopLevelInputType) -> Self {
        Boxed::new(T::type_from_top_level_input(ty))
    }
    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
        Boxed::new(T::type_into_top_level_input(self))
    }
}

impl<T: TypeSized> TypeSized for Boxed<T> {
    type ValueMaybeFromInputSized = Boxed<T::ValueMaybeFromInputSized>;
    type NonGenericSized = Boxed<T::NonGenericSized>;
}

impl<T: TypeNonGeneric> TypeNonGeneric for Boxed<T> {
    type ValueNotFromInput = Boxed<T::ValueNotFromInput>;

    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        T::type_non_generic_to_into_tokens(self)
    }

    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl<TS: TypeNonGenericIntoType<TT>, TT: Type<NonGeneric = TS>> TypeNonGenericIntoType<Boxed<TT>>
    for Boxed<TS>
{
    fn type_non_generic_into_type(self) -> Boxed<TT> {
        Boxed::new(TS::type_non_generic_into_type(*self.0))
    }
}

impl<T: TypeNonGenericSized> TypeNonGenericSized for Boxed<T> {
    type ValueNotFromInputSized = Boxed<T::ValueNotFromInputSized>;
}

impl<T: Value> Value for Boxed<T> {
    type Type = Boxed<T::Type>;

    fn ty(&self) -> Self::Type {
        Boxed::new(T::ty(self))
    }

    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        T::arbitrary_value_of_type(ty, u).map(Boxed::new)
    }

    fn value_to_serde(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::value_to_serde(self, ctx)
    }

    fn ref_value_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::ref_value_to_program(self, ctx)
    }

    fn box_value_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::box_value_to_program(self, ctx)
    }

    fn rc_value_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::rc_value_to_program(self, ctx)
    }

    fn arc_value_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::arc_value_to_program(self, ctx)
    }
}

impl<T: ValueSized> ValueSized for Boxed<T> {
    type TypeSized = Boxed<T::TypeSized>;
    fn value_to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T> + IntoTokens {
        T::value_to_program(self, ctx)
    }
}

impl<T: ValueNotFromInput> ValueNotFromInput for Boxed<T> {
    type TypeNonGeneric = Boxed<T::TypeNonGeneric>;
    fn is_unreachable(&self) -> bool {
        T::is_unreachable(self)
    }

    fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        T::ref_value_not_from_input_to_into_tokens(self)
    }

    fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        T::box_value_not_from_input_to_into_tokens(self)
    }

    fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        T::rc_value_not_from_input_to_into_tokens(self)
    }

    fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        T::arc_value_not_from_input_to_into_tokens(self)
    }
}

impl<T: ValueNotFromInputSized> ValueNotFromInputSized for Boxed<T> {
    type TypeNonGenericSized = Boxed<T::TypeNonGenericSized>;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        T::value_not_from_input_to_into_tokens(self)
    }
}
