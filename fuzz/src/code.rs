use proc_macro2::TokenStream;
use typed_quote::IntoTokens as _;

use crate::{types::KnownImplTrait, utils::impl_many};

#[derive(Debug, Default)]
pub(crate) struct Code {
    segments: CodeSegments,
    used_args: Vec<UsedArg>,
    used_generic_types: Vec<UsedGenericType>,
}

impl Code {
    pub(crate) fn chain_many(iter_code: impl IntoIterator<Item: Into<Code>>) -> Self {
        let mut res = Code::default();
        for code in iter_code {
            res.extend(code);
        }

        res
    }

    pub(crate) fn extend(&mut self, other: impl Into<Code>) {
        let mut other: Code = other.into();

        other.shift_right_indices(&ShiftRightIndices {
            used_args: self.used_args.len(),
            used_generic_types: self.used_generic_types.len(),
        });

        self.segments.0.extend(other.segments.0);
        self.used_args.extend(other.used_args);
        self.used_generic_types.extend(other.used_generic_types);
    }

    fn shift_right_indices(&mut self, shift: &ShiftRightIndices) {
        self.segments.shift_right_indices(shift);
    }
}

struct ShiftRightIndices {
    used_args: usize,
    used_generic_types: usize,
}

#[derive(Debug, Default)]
struct CodeSegments(Vec<CodeSegment>);
impl CodeSegments {
    fn shift_right_indices(&mut self, shift: &ShiftRightIndices) {
        self.0
            .iter_mut()
            .for_each(|seg| seg.shift_right_indices(shift));
    }
}

pub(crate) struct UseArgIdent(pub usize);
pub(crate) struct UseGenericTypeIdent(pub usize);
pub(crate) struct Parenthesised(pub Code);
pub(crate) struct Bracketed(pub Code);
pub(crate) struct Braced(pub Code);

#[derive(Debug)]
enum CodeSegment {
    Verbatim(TokenStream),
    UseArgIdent(usize),
    UseGenericTypeIdent(usize),
    Parenthesised(CodeSegments),
    Bracketed(CodeSegments),
    Braced(CodeSegments),
}
impl CodeSegment {
    fn shift_right_indices(&mut self, shift: &ShiftRightIndices) {
        match self {
            CodeSegment::Verbatim(_) => {}
            CodeSegment::UseArgIdent(i) => *i += shift.used_args,
            CodeSegment::UseGenericTypeIdent(i) => *i += shift.used_generic_types,
            CodeSegment::Parenthesised(code_segments) => code_segments.shift_right_indices(shift),
            CodeSegment::Bracketed(code_segments) => code_segments.shift_right_indices(shift),
            CodeSegment::Braced(code_segments) => code_segments.shift_right_indices(shift),
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct UsedArg {
    ty: Code,
}

impl UsedArg {
    pub(crate) fn new_from_type(ty: impl Into<Code>) -> Self {
        Self { ty: ty.into() }
    }
}

#[derive(Debug, Default)]
pub(crate) struct UsedGenericType {
    bounds: Code,
}

impl UsedGenericType {
    pub(crate) fn from_known_impl_trait<K: KnownImplTrait>() -> Self {
        Self {
            bounds: K::bounds().into_token_stream2().into(),
        }
    }
}
