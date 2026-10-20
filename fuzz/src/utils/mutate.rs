use mutatis::{Generate, Mutate};

#[derive(Default)]
pub struct BoxedMutator<T: ?Sized>(pub Box<T>);

impl<T: ?Sized + Mutate<V>, V: ?Sized> Mutate<V> for BoxedMutator<T> {
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut V,
    ) -> mutatis::Result<()> {
        T::mutate(&mut self.0, mutations, value)
    }
    fn mutation_count(&self, value: &V, shrink: bool) -> Option<u32> {
        T::mutation_count(&self.0, value, shrink)
    }
    fn generate_via_mutate(
        &mut self,
        context: &mut mutatis::Context,
        iters: usize,
    ) -> mutatis::Result<V>
    where
        V: Sized + Default,
    {
        T::generate_via_mutate(&mut self.0, context, iters)
    }
}

impl<T: ?Sized + Generate<V>, V> Generate<V> for BoxedMutator<T> {
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<V> {
        T::generate(&mut self.0, context)
    }
}

#[derive(Default)]
pub struct NeverMutate<G: ?Sized>(pub G);

impl<G: ?Sized, V: ?Sized> Mutate<V> for NeverMutate<G> {
    fn mutate(
        &mut self,
        _mutations: &mut mutatis::Candidates<'_>,
        _value: &mut V,
    ) -> mutatis::Result<()> {
        Ok(())
    }
    fn mutation_count(&self, value: &V, shrink: bool) -> Option<u32> {
        Some(0)
    }
}

pub trait JustGenerate<T> {
    fn just_generate(&mut self) -> T;
}

impl<G: ?Sized + JustGenerate<V>, V> Generate<V> for NeverMutate<G> {
    fn generate(&mut self, _context: &mut mutatis::Context) -> mutatis::Result<V> {
        Ok(self.0.just_generate())
    }
}
