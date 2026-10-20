use mutatis::{DefaultMutate, Generate, Mutate};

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
