use typed_quote::IntoTokens;

use crate::types::TypeInProgram;

pub(crate) enum MyCow<'a, T> {
    Borrowed(&'a T),
    Owned(T),
}

impl<'a, T> std::ops::Deref for MyCow<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        match self {
            MyCow::Borrowed(v) => v,
            MyCow::Owned(v) => v,
        }
    }
}

impl<T: TypeInProgram> TypeInProgram for MyCow<'_, T> {
    fn to_ty(&self) -> impl IntoTokens {
        T::to_ty(self)
    }

    type TypeNonGeneric = T::TypeNonGeneric;

    fn generate_sample_inputs<'a, 'g>(
        &'a self,
        g: crate::program::GeneratingSampleInputs<'g>,
    ) -> mutatis::Result<crate::types::GeneratedGenericType<'a, 'g, Self::TypeNonGeneric>> {
        T::generate_sample_inputs(self, g)
    }
}
