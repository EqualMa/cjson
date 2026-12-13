use std::borrow::BorrowMut;

use mutatis::{Candidates, DefaultMutate, Generate, Mutate};

#[derive(Debug)]
pub(crate) struct MutatorWithLimit<L: BorrowMut<Limit>, T: ?Sized> {
    limit: L,
    mutator: T,
}

#[derive(Debug)]
pub(crate) struct MutateLimitWith<T: ?Sized> {
    mutator: T,
}

impl<T> MutateLimitWith<T> {
    pub(crate) fn new(mutator: T) -> Self {
        Self { mutator }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Limit(usize);

impl Limit {
    pub const LIMITED: Self = Self(0);

    pub const fn new(limit: usize) -> Self {
        Self(limit)
    }

    pub(crate) fn acquire(&mut self) -> Result<(), ()> {
        if self.0 == 0 {
            Err(())
        } else {
            self.0 -= 1;
            Ok(())
        }
    }
    pub(crate) fn limited(&self) -> bool {
        self.0 == 0
    }
}

impl<L: BorrowMut<Limit>, T> MutatorWithLimit<L, T> {
    pub(crate) const fn new(limit: L, mutator: T) -> Self {
        Self { limit, mutator }
    }
}

pub(crate) trait MutateWithLimit<T: ?Sized> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut Limit,
        mutations: &mut Candidates<'_>,
        value: &mut T,
    ) -> mutatis::Result<()>;

    fn mutation_count_with_limit(&self, limit: &Limit, value: &T, shrink: bool) -> Option<u32> {
        let _ = (limit, value, shrink);
        None
    }
}

pub(crate) trait GenerateWithLimit<T> {
    fn generate_with_limit(
        &mut self,
        limit: &mut Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<T>;
}

pub(crate) trait MutateWithNoLimit {}
pub(crate) trait GenerateWithNoLimit {}

impl<M: ?Sized + MutateWithNoLimit + Mutate<T>, T: ?Sized> MutateWithLimit<T> for M {
    fn mutate_with_limit(
        &mut self,
        _: &mut Limit,
        mutations: &mut Candidates<'_>,
        value: &mut T,
    ) -> mutatis::Result<()> {
        self.mutate(mutations, value)
    }
    fn mutation_count_with_limit(&self, _: &Limit, value: &T, shrink: bool) -> Option<u32> {
        self.mutation_count(value, shrink)
    }
}

impl<M: ?Sized + GenerateWithNoLimit + Generate<T>, T> GenerateWithLimit<T> for M {
    fn generate_with_limit(
        &mut self,
        _: &mut Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<T> {
        self.generate(context)
    }
}

impl<L: BorrowMut<Limit>, M: ?Sized + MutateWithLimit<T>, T: ?Sized> Mutate<T>
    for MutatorWithLimit<L, M>
{
    fn mutate(&mut self, mutations: &mut Candidates<'_>, value: &mut T) -> mutatis::Result<()> {
        self.mutator
            .mutate_with_limit(self.limit.borrow_mut(), mutations, value)
    }

    fn mutation_count(&self, value: &T, shrink: bool) -> Option<u32> {
        self.mutator
            .mutation_count_with_limit(self.limit.borrow(), value, shrink)
    }
}

impl<L: BorrowMut<Limit>, M: ?Sized + GenerateWithLimit<T>, T> Generate<T>
    for MutatorWithLimit<L, M>
where
    M: MutateWithLimit<T>,
{
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<T> {
        self.mutator
            .generate_with_limit(self.limit.borrow_mut(), context)
    }
}

impl<M: ?Sized + MutateWithLimit<V>, L: BorrowMut<Limit>, V: ?Sized> Mutate<(L, V)>
    for MutateLimitWith<M>
{
    fn mutate(
        &mut self,
        mutations: &mut Candidates<'_>,
        (limit, value): &mut (L, V),
    ) -> mutatis::Result<()> {
        self.mutator
            .mutate_with_limit(limit.borrow_mut(), mutations, value)
    }

    fn mutation_count(&self, (limit, value): &(L, V), shrink: bool) -> Option<u32> {
        self.mutator
            .mutation_count_with_limit(limit.borrow(), value, shrink)
    }
}

pub(crate) trait DefaultMutateWithLimit: Sized {
    type DefaultMutateWithLimit: Default + MutateWithLimit<Self> + GenerateWithLimit<Self>;
}

pub(crate) trait DefaultMutateWithNoLimit:
    Sized + DefaultMutate<DefaultMutate: MutateWithLimit<Self> + GenerateWithLimit<Self>>
{
}

impl<T: DefaultMutateWithNoLimit> DefaultMutateWithLimit for T {
    type DefaultMutateWithLimit = T::DefaultMutate;
}

// mod boxed {
//     use super::DefaultMutateWithLimit;

//     pub(crate) struct Boxed<T>(T);

//     impl<T: DefaultMutateWithLimit> DefaultMutateWithLimit for Box<T> {
//         type DefaultMutateWithLimit = Boxed<T::DefaultMutateWithLimit>;
//     }
// }

#[derive(Debug, Default)]
pub(crate) struct StatelessMutator;

pub(crate) trait MutateMaybeStateless {
    const IS_STATELESS: bool;
}

impl<T: ?Sized + DefaultMutate<DefaultMutate: MutateMaybeStateless>> Mutate<T>
    for StatelessMutator
{
    fn mutate(&mut self, mutations: &mut Candidates<'_>, value: &mut T) -> mutatis::Result<()> {
        const { assert!(T::DefaultMutate::IS_STATELESS) }
        T::DefaultMutate::default().mutate(mutations, value)
    }
    fn mutation_count(&self, value: &T, shrink: bool) -> Option<u32> {
        const { assert!(T::DefaultMutate::IS_STATELESS) }
        T::DefaultMutate::default().mutation_count(value, shrink)
    }
}

impl<T: DefaultMutate<DefaultMutate: MutateMaybeStateless + Generate<T>>> Generate<T>
    for StatelessMutator
{
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<T> {
        const { assert!(T::DefaultMutate::IS_STATELESS) }
        T::DefaultMutate::default().generate(context)
    }
}

mod tuple;

pub(crate) struct ByRef<'a, T: ?Sized>(pub &'a mut T);

impl<T: ?Sized + MutateWithLimit<V>, V: ?Sized> MutateWithLimit<V> for ByRef<'_, T> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut Limit,
        mutations: &mut Candidates<'_>,
        value: &mut V,
    ) -> mutatis::Result<()> {
        T::mutate_with_limit(self.0, limit, mutations, value)
    }

    fn mutation_count_with_limit(&self, limit: &Limit, value: &V, shrink: bool) -> Option<u32> {
        T::mutation_count_with_limit(self.0, limit, value, shrink)
    }
}

impl<T: ?Sized + GenerateWithLimit<V>, V> GenerateWithLimit<V> for ByRef<'_, T> {
    fn generate_with_limit(
        &mut self,
        limit: &mut Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<V> {
        T::generate_with_limit(self.0, limit, context)
    }
}

pub(crate) struct MutateRef<T: ?Sized>(pub T);

impl<M: ?Sized + MutateWithLimit<V>, V: ?Sized> MutateWithLimit<&mut V> for MutateRef<M> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut Limit,
        mutations: &mut Candidates<'_>,
        value: &mut &mut V,
    ) -> mutatis::Result<()> {
        <M as MutateWithLimit<V>>::mutate_with_limit(&mut self.0, limit, mutations, value)
    }
}

pub(crate) struct BoxedMutator<T: ?Sized>(pub Box<T>);

impl<T: Default> Default for BoxedMutator<T> {
    fn default() -> Self {
        // panic!(
        //     "BoxedMutator::<{}> size={}",
        //     std::any::type_name::<T>(),
        //     std::mem::size_of::<T>(),
        // );
        Self(Default::default())
    }
}

impl<M: ?Sized + MutateWithLimit<V>, V: ?Sized> MutateWithLimit<V> for BoxedMutator<M> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut Limit,
        mutations: &mut Candidates<'_>,
        value: &mut V,
    ) -> mutatis::Result<()> {
        M::mutate_with_limit(&mut self.0, limit, mutations, value)
    }
}

impl<M: ?Sized + GenerateWithLimit<V>, V> GenerateWithLimit<V> for BoxedMutator<M> {
    fn generate_with_limit(
        &mut self,
        limit: &mut Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<V> {
        M::generate_with_limit(&mut self.0, limit, context)
    }
}

pub(crate) struct LazyMutator<T: ?Sized>(Option<Box<T>>);

impl<T: Default> Default for LazyMutator<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: Default> LazyMutator<T> {
    pub fn mutator(&mut self) -> &mut T {
        self.0.get_or_insert_with(Box::<T>::default)
    }
}

impl<M: Default + MutateWithLimit<V>, V: ?Sized> MutateWithLimit<V> for LazyMutator<M> {
    fn mutate_with_limit(
        &mut self,
        limit: &mut Limit,
        mutations: &mut Candidates<'_>,
        value: &mut V,
    ) -> mutatis::Result<()> {
        M::mutate_with_limit(self.mutator(), limit, mutations, value)
    }
}

impl<M: Default + GenerateWithLimit<V>, V> GenerateWithLimit<V> for LazyMutator<M> {
    fn generate_with_limit(
        &mut self,
        limit: &mut Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<V> {
        M::generate_with_limit(self.mutator(), limit, context)
    }
}

#[derive(Default)]
pub(crate) struct MutateWithConstLimit<T: ?Sized, const LIMIT: usize>(pub T);

impl<M: ?Sized + MutateWithLimit<V>, V: ?Sized, const LIMIT: usize>
    Mutate<ValueWithConstLimit<V, LIMIT>> for MutateWithConstLimit<M, LIMIT>
{
    fn mutate(
        &mut self,
        mutations: &mut Candidates<'_>,
        value: &mut ValueWithConstLimit<V, LIMIT>,
    ) -> mutatis::Result<()> {
        let mut limit = Limit(LIMIT);
        self.0.mutate_with_limit(&mut limit, mutations, value)
    }
    fn mutation_count(&self, value: &ValueWithConstLimit<V, LIMIT>, shrink: bool) -> Option<u32> {
        let limit = Limit(LIMIT);
        self.0.mutation_count_with_limit(&limit, value, shrink)
    }
}

impl<const LIMIT: usize, M: ?Sized + GenerateWithLimit<V> + MutateWithLimit<V>, V>
    Generate<ValueWithConstLimit<V, LIMIT>> for MutateWithConstLimit<M, LIMIT>
{
    fn generate(
        &mut self,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<ValueWithConstLimit<V, LIMIT>> {
        let mut limit = Limit(LIMIT);
        self.0
            .generate_with_limit(&mut limit, context)
            .map(ValueWithConstLimit)
    }
}

#[derive(
    Debug, Clone, Copy, arbitrary::Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize,
)]
pub(crate) struct ValueWithConstLimit<T: ?Sized, const LIMIT: usize>(pub T);

impl<T, const LIMIT: usize> From<T> for ValueWithConstLimit<T, LIMIT> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

impl<const LIMIT: usize, T: ?Sized> std::ops::Deref for ValueWithConstLimit<T, LIMIT> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const LIMIT: usize, T: ?Sized> std::ops::DerefMut for ValueWithConstLimit<T, LIMIT> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<const LIMIT: usize, T: DefaultMutateWithLimit> DefaultMutate
    for ValueWithConstLimit<T, LIMIT>
{
    type DefaultMutate = MutateWithConstLimit<T::DefaultMutateWithLimit, LIMIT>;
}
