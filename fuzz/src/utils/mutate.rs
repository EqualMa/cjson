use mutatis::{Context, DefaultMutate, Generate, Mutate, Session};

struct JustGenerator<F>(Option<F>);

impl<F, V: ?Sized> Mutate<V> for JustGenerator<F> {
    fn mutate(&mut self, _: &mut mutatis::Candidates<'_>, _: &mut V) -> mutatis::Result<()> {
        panic!("JustGenerator::mutate should not be called")
    }
}

impl<F: FnOnce(&mut Context) -> mutatis::Result<V>, V> Generate<V> for JustGenerator<F> {
    fn generate(&mut self, context: &mut Context) -> mutatis::Result<V> {
        let f = self.0.take().unwrap();
        f(context)
    }
}

pub fn session_just_generate<V>(
    session: &mut Session,
    f: impl FnOnce(&mut Context) -> mutatis::Result<V>,
) -> mutatis::Result<V> {
    session.generate_with(&mut JustGenerator(Some(f)))
}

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

pub(crate) struct SmartSizedGenerator<'a, T: 'a>(Option<Box<dyn 'a + Generate<T>>>);

impl<'a, T> Default for SmartSizedGenerator<'a, T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<'a, T: DefaultMutate<DefaultMutate: Generate<T>>> SmartSizedGenerator<'a, T> {
    const IS_STATELESS: bool = size_of::<T::DefaultMutate>() == 0;
    fn use_mutator<R>(&mut self, f: impl FnOnce(&mut dyn Generate<T>) -> R) -> R {
        if Self::IS_STATELESS {
            // stateless
            let mut m = T::DefaultMutate::default();
            f(&mut m)
        } else {
            let m = self
                .0
                .get_or_insert_with(|| Box::<T::DefaultMutate>::default());

            f(&mut **m)
        }
    }
}

impl<'a, T: DefaultMutate<DefaultMutate: Generate<T>>> Mutate<T> for SmartSizedGenerator<'a, T> {
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut T,
    ) -> mutatis::Result<()> {
        self.use_mutator(|m| m.mutate(mutations, value))
    }

    fn mutation_count(&self, value: &T, shrink: bool) -> Option<u32> {
        if Self::IS_STATELESS {
            let m = T::DefaultMutate::default();
            m.mutation_count(value, shrink)
        } else {
            match &self.0 {
                Some(m) => (*m).mutation_count(value, shrink),
                None => None,
            }
        }
    }
}

impl<'a, T: DefaultMutate<DefaultMutate: Generate<T>>> Mutate<Box<T>>
    for SmartSizedGenerator<'a, T>
{
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut Box<T>,
    ) -> mutatis::Result<()> {
        <Self as Mutate<T>>::mutate(self, mutations, value)
    }
    fn mutation_count(&self, value: &Box<T>, shrink: bool) -> Option<u32> {
        <Self as Mutate<T>>::mutation_count(self, value, shrink)
    }
}

impl<'a, T: DefaultMutate<DefaultMutate: Generate<T>>> Generate<T> for SmartSizedGenerator<'a, T> {
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<T> {
        self.use_mutator(|m| m.generate(context))
    }
}

impl<'a, T: DefaultMutate<DefaultMutate: Generate<T>>> Generate<Box<T>>
    for SmartSizedGenerator<'a, T>
{
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<Box<T>> {
        <Self as Generate<T>>::generate(self, context).map(Box::new)
    }
}

pub(crate) type SmartSizedGenerator2<'a, T, M, const M_IS_ZERO_SIZED: bool> =
    <Bool<M_IS_ZERO_SIZED> as IfElse<M, SmartSizedGeneratorInner<'a, T>>>::Output;

pub(crate) enum Bool<const YES: bool> {}

pub(crate) trait IfElse<T, M> {
    type Output;
}

impl<T, F> IfElse<T, F> for Bool<false> {
    type Output = F;
}
impl<T, F> IfElse<T, F> for Bool<true> {
    type Output = T;
}

pub(crate) struct SmartSizedGeneratorInner<'a, T: 'a>(pub Box<dyn 'a + Generate<T>>);

impl<'a, T: DefaultMutate<DefaultMutate: Generate<T>>> Default for SmartSizedGeneratorInner<'a, T> {
    fn default() -> Self {
        Self(Box::<T::DefaultMutate>::default())
    }
}

wrap_mutator!(
    mutate_generics![T],
    generate_generics![T],
    |self: SmartSizedGeneratorInner<'_, T>| self.0,
    ValueType![T],
    |v| v,
    |v| v,
    ::std::convert::identity,
);
