use mutatis::{DefaultMutate, Generate, Mutate};

use crate::default_mutator::{DefaultMutateWithLimit, GenerateWithLimit, MutateWithLimit};

use super::Boxed;

#[derive(Default)]
pub(crate) struct BoxedMutator<T>(pub T);

impl<T: DefaultMutate> DefaultMutate for Boxed<T> {
    type DefaultMutate = BoxedMutator<T::DefaultMutate>;
}

impl<T: Mutate<V>, V> Mutate<Boxed<V>> for BoxedMutator<T> {
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut Boxed<V>,
    ) -> mutatis::Result<()> {
        self.0
            .by_ref()
            .proj(|v: &mut Boxed<V>| &mut v.0)
            .mutate(mutations, value)
    }
    fn mutation_count(&self, value: &Boxed<V>, shrink: bool) -> Option<u32> {
        self.0.mutation_count(value, shrink)
    }
}

impl<T: Generate<V>, V> Generate<Boxed<V>> for BoxedMutator<T> {
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<Boxed<V>> {
        self.0.generate(context).map(Boxed::new)
    }
}

impl<T: MutateWithLimit<V>, V> MutateWithLimit<Boxed<V>> for BoxedMutator<T> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut Boxed<V>,
    ) -> mutatis::Result<()> {
        // TODO: acquire limit?
        self.0.mutate_with_limit(limit, mutations, &mut value.0)
    }
    fn mutation_count_with_limit(
        &self,
        limit: &crate::default_mutator::Limit,
        value: &Boxed<V>,
        shrink: bool,
    ) -> Option<u32> {
        self.0.mutation_count_with_limit(limit, &value.0, shrink)
    }
}
impl<T: GenerateWithLimit<V>, V> GenerateWithLimit<Boxed<V>> for BoxedMutator<T> {
    fn generate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<Boxed<V>> {
        self.0.generate_with_limit(limit, context).map(Boxed::new)
    }
}
impl<T: DefaultMutateWithLimit> DefaultMutateWithLimit for Boxed<T> {
    type DefaultMutateWithLimit = BoxedMutator<T::DefaultMutateWithLimit>;
}
