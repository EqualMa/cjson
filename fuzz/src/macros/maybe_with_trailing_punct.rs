use arbitrary::Arbitrary;
use mutatis::Mutate;
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote};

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

impl<T: ToProgram, P: Punct> ToProgram for MaybeWithTrailing<T, P> {
    fn to_program(
        &self,
        ctx: &mut crate::program::ProgramContext,
    ) -> impl use<'_, T, P> + IntoTokens {
        let Self {
            segments,
            trailing_comma,
            punct,
        } = self;
        let mut ts = TokenStream::new();

        let punct = punct.to_punct();

        let mut not_first = false;
        segments.iter().for_each(|seg| {
            if not_first {
                ts.extend([punct.to_token_stream2()]);
            } else {
                not_first = true;
            }
            ts.extend([seg.to_program(ctx).into_token_stream2()]);
        });

        if *trailing_comma {
            ts.extend([punct.into_token_stream2()]);
        }

        ts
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
