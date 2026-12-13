use arbitrary::Arbitrary;
use mutatis::{DefaultMutate, Generate, Mutate};
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    macros::{AnythingInProgram, ErasedAnythingInProgram, ValueOfErasedAnythingInProgram},
    program::GeneratingSampleInputs,
};

use super::ToProgram;

pub(crate) trait Punct: Default {
    fn to_punct(&self) -> impl ToTokens;
}

#[derive(Debug, Default, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct Comma;

impl Punct for Comma {
    fn to_punct(&self) -> impl ToTokens {
        quote!(,)
    }
}

#[derive(Debug, Default, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct Semicolon;

impl Punct for Semicolon {
    fn to_punct(&self) -> impl ToTokens {
        quote!(;)
    }
}

pub(crate) type MaybeWithTrailingComma<T> = MaybeWithTrailing<T, Comma>;
pub(crate) type MaybeWithTrailingSemicolon<T> = MaybeWithTrailing<T, Semicolon>;

const MAX_LEN: usize = 10;

#[derive(Debug, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MaybeWithTrailing<T, P> {
    segments: VecWithMaxLen<T, MAX_LEN>,
    /// Asserts `!(segments.is_empty() && trailing_comma)`
    trailing_comma: bool,
    punct: P,
}

// TODO: deserialize with validation
#[derive(Debug, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct VecWithMaxLen<T, const MAX_LEN: usize>(Vec<T>);

impl<T, const MAX_LEN: usize> Default for VecWithMaxLen<T, MAX_LEN> {
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T, const MAX_LEN: usize> std::ops::Deref for VecWithMaxLen<T, MAX_LEN> {
    type Target = Vec<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Default)]
pub(crate) struct VecWithMaxLenMutator<T> {
    mutator: T,
}

impl<T: DefaultMutate<DefaultMutate: Generate<T>>, const MAX_LEN: usize> DefaultMutate
    for VecWithMaxLen<T, MAX_LEN>
{
    type DefaultMutate = VecWithMaxLenMutator<T::DefaultMutate>;
}

impl<T, TM: Generate<T>, const MAX_LEN: usize> Mutate<VecWithMaxLen<T, MAX_LEN>>
    for VecWithMaxLenMutator<TM>
{
    fn mutate(
        &mut self,
        c: &mut mutatis::Candidates<'_>,
        VecWithMaxLen(value): &mut VecWithMaxLen<T, MAX_LEN>,
    ) -> mutatis::Result<()> {
        // Add an element.
        if !c.shrink() && value.len() < MAX_LEN {
            c.mutation(|ctx| {
                let index = ctx.rng().gen_index(value.len() + 1).unwrap();
                let elem = self.mutator.generate(ctx)?;
                value.insert(index, elem);
                Ok(())
            })?;
        }

        // Remove an element.
        if !value.is_empty() {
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

    fn mutation_count(
        &self,
        VecWithMaxLen(value): &VecWithMaxLen<T, MAX_LEN>,
        shrink: bool,
    ) -> core::option::Option<u32> {
        let mut count = 0u32;
        // Add an element.
        if !shrink && value.len() < MAX_LEN {
            count += 1;
        }
        // Remove an element.
        if !value.is_empty() {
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

impl<T, TM: Generate<T>, const MAX_LEN: usize> Generate<VecWithMaxLen<T, MAX_LEN>>
    for VecWithMaxLenMutator<TM>
{
    fn generate(
        &mut self,
        ctx: &mut mutatis::Context,
    ) -> mutatis::Result<VecWithMaxLen<T, MAX_LEN>> {
        self.generate_via_mutate(ctx, 1)
    }
}

pub(crate) struct MaybeWithTrailingToProgram<'a, T, TP: AnythingInProgram, P: ToTokens> {
    pub segments: Vec<(&'a T, TP)>,
    pub trailing_comma: bool,
    pub punct: P,
}

impl<T, TP: AnythingInProgram, P: ToTokens> MaybeWithTrailingToProgram<'_, T, TP, P> {
    pub(crate) fn to_tokens(&self) -> impl IntoTokens {
        let Self {
            segments,
            trailing_comma,
            punct,
        } = self;
        let mut ts = TokenStream::new();

        let mut not_first = false;
        segments.iter().for_each(|seg| {
            if not_first {
                ts.extend([punct.to_token_stream2()]);
            } else {
                not_first = true;
            }
            ts.extend([seg.1.to_tokens().into_token_stream2()]);
        });

        if *trailing_comma {
            ts.extend([punct.into_token_stream2()]);
        }

        ts
    }

    pub(crate) fn generate_sample_inputs(
        &self,
        mut g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        self.segments
            .iter()
            .map(|(_, seg_in_program)| seg_in_program.generate_sample_inputs(g.as_mut()))
            .collect()
    }
}

impl<T: ToProgram, P: Punct> MaybeWithTrailing<T, P> {
    pub(crate) fn to_program(
        &self,
        mut ctx: crate::program::ProgramContext<'_, '_>,
    ) -> MaybeWithTrailingToProgram<
        '_,
        T,
        // should be erased to avoid `overflow evaluating the requirement`
        // impl use<'_, T, P> + AnythingInProgram,
        Box<ValueOfErasedAnythingInProgram<dyn '_ + ErasedAnythingInProgram>>,
        impl use<'_, T, P> + ToTokens,
    > {
        let Self {
            segments,
            trailing_comma,
            punct,
        } = self;

        let punct = punct.to_punct();

        MaybeWithTrailingToProgram {
            segments: segments
                .iter()
                .map(|v| (v, T::to_program(v, ctx.as_mut()).box_erased()))
                .collect(),
            trailing_comma: *trailing_comma,
            punct,
        }
    }
}

impl<'a, T: Arbitrary<'a>, P: Punct> Arbitrary<'a> for MaybeWithTrailing<T, P> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let len = u.int_in_range(0..=MAX_LEN)?;
        let mut segments = Vec::with_capacity(len);
        for _ in 0..len {
            segments.push(u.arbitrary()?);
        }

        let trailing_comma = if len == 0 { false } else { bool::arbitrary(u)? };

        Ok(Self {
            segments: VecWithMaxLen(segments),
            trailing_comma,
            punct: Default::default(),
        })
    }
}
