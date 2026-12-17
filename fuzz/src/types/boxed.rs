use std::ops::Deref;

use typed_quote::IntoTokens;

use crate::{
    program::ProgramContext,
    types::{
        ErasedTypeInProgram, GeneratedGenericType, Type, TypeInProgram, TypeNonGeneric,
        TypeNonGenericIntoType, TypeNonGenericSized, TypeSized,
    },
    values::{
        ErasedValueInProgram, ErasedValueInProgramSized, Value, ValueInProgram,
        ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized, ValueSized,
    },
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

pub(crate) struct BoxedTypeToProgram<T: ?Sized>(Box<T>);

type BoxedTypeToProgramErased<'a, TNG> =
    BoxedTypeToProgram<dyn 'a + ErasedTypeInProgram<ErasedTypeNonGeneric = TNG>>;

impl<T> BoxedTypeToProgram<T> {
    fn new(t: T) -> Self {
        Self(Box::new(t))
    }

    fn erase<'a>(self) -> BoxedTypeToProgramErased<'a, T::TypeNonGeneric>
    where
        T: 'a + TypeInProgram,
    {
        BoxedTypeToProgram(self.0)
    }
}

impl<T: ?Sized + TypeInProgram> TypeInProgram for BoxedTypeToProgram<T> {
    fn to_ty(&self) -> impl IntoTokens {
        T::to_ty(&self.0)
    }
    type TypeNonGeneric = Boxed<T::TypeNonGeneric>;
    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        let ty = self.0.generate_sample_inputs(g)?.into_owned();
        Ok(GeneratedGenericType::Owned(Boxed::new(ty)))
    }
}

impl<T: Type> Type for Boxed<T> {
    // We Box everything for simplicity which might not be necessary
    type NonGeneric = Boxed<T::NonGeneric>;
    type ValueMaybeFromInput = Boxed<T::ValueMaybeFromInput>;

    type TypeToProgram<'a>
        = BoxedTypeToProgramErased<'a, T::NonGeneric>
    where
        Self: 'a;

    fn type_to_program(&self, ctx: ProgramContext<'_, '_>) -> Self::TypeToProgram<'_> {
        BoxedTypeToProgram::new(T::type_to_program(self, ctx)).erase()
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

    fn type_non_generic_to_program(&self) -> Self::TypeToProgram<'_> {
        BoxedTypeToProgram::new(T::type_non_generic_to_program(self)).erase()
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

    fn generate_value_of_type(
        ty: &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        T::generate_value_of_type(ty, limit, cx).map(Boxed::new)
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        self.0.mutate_without_mutating_type(limit, mutations)
    }

    fn value_to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_, T> + ValueInProgram {
        Box::new(T::value_to_program(self, ctx)) as Box<dyn '_ + ErasedValueInProgram>
    }
}

impl<T: ValueSized> ValueSized for Boxed<T> {
    type TypeSized = Boxed<T::TypeSized>;

    fn value_sized_to_program(
        &self,
        ctx: ProgramContext<'_, '_>,
    ) -> impl use<'_, T> + ValueInProgramSized {
        Box::new(T::value_sized_to_program(self, ctx)) as Box<dyn '_ + ErasedValueInProgramSized>
    }
}

impl<T: ValueNotFromInput> ValueNotFromInput for Boxed<T> {
    type TypeNonGeneric = Boxed<T::TypeNonGeneric>;
    fn is_unreachable(&self) -> bool {
        T::is_unreachable(self)
    }

    fn value_not_from_input_to_program(&self) -> impl ValueInProgram {
        Box::new(T::value_not_from_input_to_program(self)) as Box<dyn '_ + ErasedValueInProgram>
    }
}

impl<T: ValueNotFromInputSized> ValueNotFromInputSized for Boxed<T> {
    type TypeNonGenericSized = Boxed<T::TypeNonGenericSized>;
    fn value_not_from_input_sized_to_program(&self) -> impl ValueInProgramSized {
        Box::new(T::value_not_from_input_sized_to_program(self))
            as Box<dyn '_ + ErasedValueInProgramSized>
    }
}
