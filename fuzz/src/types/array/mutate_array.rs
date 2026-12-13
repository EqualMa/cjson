use crate::{
    default_mutator::{DefaultMutateWithLimit, GenerateWithLimit, MutateWithLimit},
    types::TypeSized,
};

use super::{super::TypeOfArray, ArrayLen};

impl<T: TypeSized> DefaultMutateWithLimit for TypeOfArray<T> {
    type DefaultMutateWithLimit = Mutator<T::DefaultMutateWithLimit>;
}

#[derive(Default)]
pub struct Mutator<M>(
    M,
    <ArrayLen as DefaultMutateWithLimit>::DefaultMutateWithLimit,
);

impl<T: TypeSized, M: MutateWithLimit<T>> MutateWithLimit<TypeOfArray<T>> for Mutator<M> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut TypeOfArray<T>,
    ) -> mutatis::Result<()> {
        () = self.0.mutate_with_limit(limit, mutations, &mut value.0)?;
        () = self.1.mutate_with_limit(limit, mutations, &mut value.1)?;
        Ok(())
    }
    fn mutation_count_with_limit(
        &self,
        limit: &crate::default_mutator::Limit,
        value: &TypeOfArray<T>,
        shrink: bool,
    ) -> Option<u32> {
        let mut n = 0;
        n += self.0.mutation_count_with_limit(limit, &value.0, shrink)?;
        n += self.1.mutation_count_with_limit(limit, &value.1, shrink)?;
        Some(n)
    }
}

impl<T: TypeSized, M: GenerateWithLimit<T>> GenerateWithLimit<TypeOfArray<T>> for Mutator<M> {
    fn generate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<TypeOfArray<T>> {
        Ok(TypeOfArray(
            self.0.generate_with_limit(limit, context)?,
            self.1.generate_with_limit(limit, context)?,
        ))
    }
}
