use super::{DefaultMutateWithLimit, GenerateWithLimit, MutateWithLimit};

#[derive(Default)]
pub struct TupleMutator<M: ?Sized>(M);

impl<T0: DefaultMutateWithLimit, T1: DefaultMutateWithLimit> DefaultMutateWithLimit for (T0, T1) {
    type DefaultMutateWithLimit =
        TupleMutator<(T0::DefaultMutateWithLimit, T1::DefaultMutateWithLimit)>;
}

impl<M0: MutateWithLimit<T0>, M1: MutateWithLimit<T1>, T0, T1> MutateWithLimit<(T0, T1)>
    for TupleMutator<(M0, M1)>
where
    M1: ?Sized,
    T1: ?Sized,
{
    fn mutate_with_limit(
        &mut self,
        limit: &mut super::Limit,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut (T0, T1),
    ) -> mutatis::Result<()> {
        let Self((m0, m1)) = self;
        let (t0, t1) = value;
        () = m0.mutate_with_limit(limit, mutations, t0)?;
        () = m1.mutate_with_limit(limit, mutations, t1)?;
        Ok(())
    }
    fn mutation_count_with_limit(
        &self,
        limit: &super::Limit,
        value: &(T0, T1),
        shrink: bool,
    ) -> Option<u32> {
        let mut n = 0;
        let Self((m0, m1)) = self;
        let (t0, t1) = value;
        n += m0.mutation_count_with_limit(limit, t0, shrink)?;
        n += m1.mutation_count_with_limit(limit, t1, shrink)?;
        Some(n)
    }
}

impl<M0: GenerateWithLimit<T0>, M1: GenerateWithLimit<T1>, T0, T1> GenerateWithLimit<(T0, T1)>
    for TupleMutator<(M0, M1)>
where
    M1: ?Sized,
{
    fn generate_with_limit(
        &mut self,
        limit: &mut super::Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<(T0, T1)> {
        let Self((m0, m1)) = self;

        Ok((
            m0.generate_with_limit(limit, context)?,
            m1.generate_with_limit(limit, context)?,
        ))
    }
}
