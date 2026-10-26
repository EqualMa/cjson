use arbitrary::Arbitrary;
use mutatis::Mutate;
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

#[derive(Debug, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MaybeWithTrailing<T, P> {
    segments: Vec<T>,
    /// Asserts `!(segments.is_empty() && trailing_comma)`
    trailing_comma: bool,
    punct: P,
}

#[cfg(remove)]
mod mutate;

impl<T, P> MaybeWithTrailing<T, P> {
    pub(crate) fn items(&self) -> &[T] {
        &self.segments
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
        let len = u.int_in_range(0..=20)?;
        let mut segments = Vec::with_capacity(len);
        for _ in 0..len {
            segments.push(u.arbitrary()?);
        }

        let trailing_comma = if len == 0 { false } else { bool::arbitrary(u)? };

        Ok(Self {
            segments,
            trailing_comma,
            punct: Default::default(),
        })
    }
}
