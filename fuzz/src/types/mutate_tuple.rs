use mutatis::{Candidates, Context, DefaultMutate, Generate, Mutate, mutators as m};

use crate::default_mutator::{DefaultMutateWithLimit, GenerateWithLimit, MutateWithLimit};

use super::CJsonTuple;

impl<T: DefaultMutate<DefaultMutate: Generate<T>>> DefaultMutate for CJsonTuple<T> {
    type DefaultMutate = CJsonTupleMutator<T::DefaultMutate>;
}

impl<T: DefaultMutateWithLimit> DefaultMutateWithLimit for CJsonTuple<T> {
    type DefaultMutateWithLimit = CJsonTupleMutator<T::DefaultMutateWithLimit>;
}

#[derive(Default)]
pub(crate) struct CJsonTupleMutator<M> {
    mutator: M,
}

impl<M, T> Mutate<CJsonTuple<T>> for CJsonTupleMutator<M>
where
    M: Generate<T>,
{
    #[inline]
    fn mutate(
        &mut self,
        c: &mut Candidates,
        CJsonTuple(value): &mut CJsonTuple<T>,
    ) -> mutatis::Result<()> {
        // Add an element.
        if !c.shrink() && value.len() < CJsonTuple::LEN_RANGE.last {
            c.mutation(|ctx| {
                let index = ctx.rng().gen_index(value.len() + 1).unwrap();
                let elem = self.mutator.generate(ctx)?;
                value.insert(index, elem);
                Ok(())
            })?;
        }

        // Remove an element.
        if value.len() > CJsonTuple::LEN_RANGE.start {
            c.mutation(|ctx| {
                let index = ctx.rng().gen_index(value.len()).unwrap();
                value.remove(index);
                Ok(())
            })?;
        }

        // Swap two elements.
        if value.len() >= 2 {
            c.mutation(|ctx| {
                let i = ctx.rng().gen_index(value.len()).unwrap();
                let j = ctx.rng().gen_index(value.len()).unwrap();
                value.swap(i, j);
                Ok(())
            })?;
        }

        // Mutate an existing element.
        for x in value {
            self.mutator.mutate(c, x)?;
        }

        Ok(())
    }

    #[inline]
    fn mutation_count(
        &self,
        CJsonTuple(value): &CJsonTuple<T>,
        shrink: bool,
    ) -> core::option::Option<u32> {
        let mut count = 0u32;
        // Add an element.
        if !shrink && value.len() < CJsonTuple::LEN_RANGE.last {
            count += 1;
        }
        // Remove an element.
        if value.len() > CJsonTuple::LEN_RANGE.start {
            count += 1;
        }
        // Swap two elements.
        if value.len() >= 2 {
            count += 1;
        }
        // Mutate an existing element.
        for x in value {
            count += self.mutator.mutation_count(x, shrink)?;
        }
        Some(count)
    }
}

impl<M, T> Generate<CJsonTuple<T>> for CJsonTupleMutator<M>
where
    M: Generate<T>,
{
    #[inline]
    fn generate(&mut self, ctx: &mut Context) -> mutatis::Result<CJsonTuple<T>> {
        let len = m::mrange::<usize>(CJsonTuple::LEN_RANGE.into()).generate(ctx)?;

        (0..len)
            .map(|_i| self.mutator.generate(ctx))
            .collect::<mutatis::Result<Vec<T>>>()
            .map(CJsonTuple)
    }
}

impl<M, T> MutateWithLimit<CJsonTuple<T>> for CJsonTupleMutator<M>
where
    M: GenerateWithLimit<T> + MutateWithLimit<T>,
{
    #[inline]
    fn mutate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        c: &mut Candidates,
        CJsonTuple(value): &mut CJsonTuple<T>,
    ) -> mutatis::Result<()> {
        // Add an element.
        if !c.shrink() && value.len() < CJsonTuple::LEN_RANGE.last {
            c.mutation(|ctx| {
                let index = ctx.rng().gen_index(value.len() + 1).unwrap();
                let elem = self.mutator.generate_with_limit(limit, ctx)?;
                value.insert(index, elem);
                Ok(())
            })?;
        }

        // Remove an element.
        if value.len() > CJsonTuple::LEN_RANGE.start {
            c.mutation(|ctx| {
                let index = ctx.rng().gen_index(value.len()).unwrap();
                value.remove(index);
                Ok(())
            })?;
        }

        // Swap two elements.
        if value.len() >= 2 {
            c.mutation(|ctx| {
                let i = ctx.rng().gen_index(value.len()).unwrap();
                let j = ctx.rng().gen_index(value.len()).unwrap();
                value.swap(i, j);
                Ok(())
            })?;
        }

        // Mutate an existing element.
        for x in value {
            self.mutator.mutate_with_limit(limit, c, x)?;
        }

        Ok(())
    }

    #[inline]
    fn mutation_count_with_limit(
        &self,
        limit: &crate::default_mutator::Limit,
        CJsonTuple(value): &CJsonTuple<T>,
        shrink: bool,
    ) -> core::option::Option<u32> {
        let mut count = 0u32;
        // Add an element.
        if !shrink && value.len() < CJsonTuple::LEN_RANGE.last {
            count += 1;
        }
        // Remove an element.
        if value.len() > CJsonTuple::LEN_RANGE.start {
            count += 1;
        }
        // Swap two elements.
        if value.len() >= 2 {
            count += 1;
        }
        // Mutate an existing element.
        for x in value {
            count += self.mutator.mutation_count_with_limit(limit, x, shrink)?;
        }
        Some(count)
    }
}

impl<M, T> GenerateWithLimit<CJsonTuple<T>> for CJsonTupleMutator<M>
where
    M: GenerateWithLimit<T>,
{
    #[inline]
    fn generate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        ctx: &mut Context,
    ) -> mutatis::Result<CJsonTuple<T>> {
        let len = m::mrange::<usize>(CJsonTuple::LEN_RANGE.into()).generate(ctx)?;

        (0..len)
            .map(|_i| self.mutator.generate_with_limit(limit, ctx))
            .collect::<mutatis::Result<Vec<T>>>()
            .map(CJsonTuple)
    }
}
