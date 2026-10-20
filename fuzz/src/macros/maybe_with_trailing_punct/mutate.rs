use mutatis::{DefaultMutate, Generate, Mutate};

use crate::utils::impl_many;

use super::MaybeWithTrailing;

#[derive(Default)]
pub(crate) struct MaybeWithTrailingMutator<
    // = <Vec<T> as DefaultMutate>::DefaultMutate,
    MutatorT0,
    MutatorT1 = <bool as DefaultMutate>::DefaultMutate,
> {
    segments: MutatorT0,
    trailing_comma: MutatorT1,
}

impl<T, MutatorT0, MutatorT1, P> Mutate<MaybeWithTrailing<T, P>>
    for MaybeWithTrailingMutator<MutatorT0, MutatorT1>
where
    MutatorT0: Mutate<Vec<T>>,
    MutatorT1: Mutate<bool>,
{
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates,
        value: &mut MaybeWithTrailing<T, P>,
    ) -> mutatis::Result<()> {
        self.segments.mutate(mutations, &mut value.segments)?;
        self.trailing_comma
            .mutate(mutations, &mut value.trailing_comma)?;
        Ok(())
    }
    #[inline]
    fn mutation_count(
        &self,
        value: &MaybeWithTrailing<T, P>,
        shrink: bool,
    ) -> core::option::Option<u32> {
        let mut _count = 0u32;
        _count += self.segments.mutation_count(&value.segments, shrink)?;
        _count += self
            .trailing_comma
            .mutation_count(&value.trailing_comma, shrink)?;
        Some(_count)
    }
}

impl<T, MutatorT0, MutatorT1, P> Generate<MaybeWithTrailing<T, P>>
    for MaybeWithTrailingMutator<MutatorT0, MutatorT1>
where
    MutatorT0: Generate<Vec<T>>,
    MutatorT1: Generate<bool>,
    P: Default,
{
    fn generate(&mut self, cx: &mut mutatis::Context) -> mutatis::Result<MaybeWithTrailing<T, P>> {
        Ok(MaybeWithTrailing {
            segments: self.segments.generate(cx)?,
            trailing_comma: self.trailing_comma.generate(cx)?,
            punct: P::default(),
        })
    }
}

impl<T, P> DefaultMutate for MaybeWithTrailing<T, P>
where
    Vec<T>: DefaultMutate,
{
    type DefaultMutate = MaybeWithTrailingMutator<<Vec<T> as DefaultMutate>::DefaultMutate>;
}

#[cfg(remove)]
impl_many!({
    {
        {
            use super::super::MacroJsonArraySegment as T;
            use super::Comma as P;
        }
        {
            use super::super::MacroJsonObjectSegment as T;
            use super::Semicolon as P;
        }
    }

    impl DefaultMutate for MaybeWithTrailing<T, P> {
        type DefaultMutate = MaybeWithTrailingMutator<<Vec<T> as DefaultMutate>::DefaultMutate>;
    }
});
