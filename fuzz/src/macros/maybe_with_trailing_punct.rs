use arbitrary::Arbitrary;
use mutatis::{DefaultMutate, Generate, Mutate};
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    default_mutator::{
        DefaultMutateWithLimit, DefaultMutateWithNoLimit, GenerateWithLimit, GenerateWithNoLimit,
        LazyMutator, MutateLimitWith, MutateWithLimit, MutateWithNoLimit, MutatorWithLimit,
    },
    macros::{AnythingInProgram, ErasedAnythingInProgram, ValueOfErasedAnythingInProgram},
    program::GeneratingSampleInputs,
    simple_enum::impl_mutate_for_simple_enum,
};

use super::ToProgram;

pub(crate) trait Punct: Default + DefaultMutateWithNoLimit {
    fn to_punct(&self) -> impl ToTokens;
}

#[derive(Debug, Default, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct Comma;

impl MutateWithNoLimit for CommaMutator {}
impl GenerateWithNoLimit for CommaMutator {}
impl DefaultMutateWithNoLimit for Comma {}

impl Punct for Comma {
    fn to_punct(&self) -> impl ToTokens {
        quote!(,)
    }
}

#[derive(Debug, Default, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct Semicolon;

impl MutateWithNoLimit for SemicolonMutator {}
impl GenerateWithNoLimit for SemicolonMutator {}
impl DefaultMutateWithNoLimit for Semicolon {}

impl Punct for Semicolon {
    fn to_punct(&self) -> impl ToTokens {
        quote!(;)
    }
}

pub(crate) type MaybeWithTrailingComma<T> = MaybeWithTrailing<T, Comma>;
pub(crate) type MaybeWithTrailingSemicolon<T> = MaybeWithTrailing<T, Semicolon>;

const MAX_LEN: usize = 10;

#[derive(Debug, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MaybeWithTrailing<T, P> {
    segments: VecWithMaxLen<T, MAX_LEN>,
    /// Asserts `!(segments.is_empty() && trailing_comma)`
    trailing_comma: bool,
    punct: P,
}

impl<T, P: Default> Default for MaybeWithTrailing<T, P> {
    fn default() -> Self {
        Self {
            segments: Default::default(),
            trailing_comma: false,
            punct: Default::default(),
        }
    }
}

impl<T: DefaultMutateWithLimit, P: DefaultMutateWithLimit> DefaultMutateWithLimit
    for MaybeWithTrailing<T, P>
{
    type DefaultMutateWithLimit = MutateMaybeWithTrailing<
        <VecWithMaxLen<T, MAX_LEN> as DefaultMutateWithLimit>::DefaultMutateWithLimit,
        <bool as DefaultMutateWithLimit>::DefaultMutateWithLimit,
        P::DefaultMutateWithLimit,
    >;
}

#[derive(Default)]
pub(crate) struct MutateMaybeWithTrailing<MS, MT, MP> {
    segments: MS,
    trailing_comma: MT,
    punct: MP,
}

impl<
    T,
    P,
    MS: MutateWithLimit<VecWithMaxLen<T, MAX_LEN>>,
    MT: MutateWithLimit<bool>,
    MP: MutateWithLimit<P>,
> MutateWithLimit<MaybeWithTrailing<T, P>> for MutateMaybeWithTrailing<MS, MT, MP>
{
    fn mutate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut MaybeWithTrailing<T, P>,
    ) -> mutatis::Result<()> {
        () = MutatorWithLimit::new(
            &mut *limit,
            crate::default_mutator::ByRef(&mut self.segments),
        )
        .map(|_, segments| {
            if segments.is_empty() {
                value.trailing_comma = false;
            }
            Ok(())
        })
        .mutate(mutations, &mut value.segments)?;

        if !value.segments.is_empty() {
            () = self.trailing_comma.mutate_with_limit(
                limit,
                mutations,
                &mut value.trailing_comma,
            )?;
        }

        () = self
            .punct
            .mutate_with_limit(limit, mutations, &mut value.punct)?;

        Ok(())
    }
}

impl<
    T,
    P,
    MS: GenerateWithLimit<VecWithMaxLen<T, MAX_LEN>>,
    MT: GenerateWithLimit<bool>,
    MP: GenerateWithLimit<P>,
> GenerateWithLimit<MaybeWithTrailing<T, P>> for MutateMaybeWithTrailing<MS, MT, MP>
{
    fn generate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        context: &mut mutatis::Context,
    ) -> mutatis::Result<MaybeWithTrailing<T, P>> {
        let segments = self.segments.generate_with_limit(limit, context)?;

        let trailing_comma = if segments.is_empty() {
            false
        } else {
            self.trailing_comma.generate_with_limit(limit, context)?
        };
        let punct = self.punct.generate_with_limit(limit, context)?;

        Ok(MaybeWithTrailing {
            segments,
            trailing_comma,
            punct,
        })
    }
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

impl<T: DefaultMutateWithLimit, const MAX_LEN: usize> DefaultMutateWithLimit
    for VecWithMaxLen<T, MAX_LEN>
{
    // TODO: removing LazyMutator will cause cycle when compiling
    type DefaultMutateWithLimit = LazyMutator<VecWithMaxLenMutator<T::DefaultMutateWithLimit>>;
}

impl<T, TM: MutateWithLimit<T> + GenerateWithLimit<T>, const MAX_LEN: usize>
    MutateWithLimit<VecWithMaxLen<T, MAX_LEN>> for VecWithMaxLenMutator<TM>
{
    fn mutate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        c: &mut mutatis::Candidates<'_>,
        VecWithMaxLen(value): &mut VecWithMaxLen<T, MAX_LEN>,
    ) -> mutatis::Result<()> {
        // Add an element.
        if !c.shrink() && !limit.limited() && value.len() < MAX_LEN {
            c.mutation(|ctx| {
                limit.acquire().expect("should be checked");

                let index = ctx.rng().gen_index(value.len() + 1).unwrap();
                let elem = self.mutator.generate_with_limit(limit, ctx)?;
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
            self.mutator.mutate_with_limit(limit, c, x)?;
        }

        Ok(())
    }
}

impl<T, TM: GenerateWithLimit<T>, const MAX_LEN: usize> GenerateWithLimit<VecWithMaxLen<T, MAX_LEN>>
    for VecWithMaxLenMutator<TM>
{
    fn generate_with_limit(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        ctx: &mut mutatis::Context,
    ) -> mutatis::Result<VecWithMaxLen<T, MAX_LEN>> {
        let Ok(()) = limit.acquire() else {
            return Ok(VecWithMaxLen::default());
        };

        let len = ctx.rng().gen_index(MAX_LEN + 1).unwrap();
        assert!(len <= MAX_LEN);

        let values = (0..len)
            .map(|_| self.mutator.generate_with_limit(limit, ctx))
            .collect::<mutatis::Result<_>>()?;
        Ok(VecWithMaxLen(values))
    }
}

pub(crate) struct MaybeWithTrailingToProgram<T, P: ToTokens> {
    pub segments: Vec<T>,
    pub trailing_comma: bool,
    pub punct: P,
}

impl<T, TP: AnythingInProgram, P: ToTokens> MaybeWithTrailingToProgram<(T, TP), P> {
    pub(crate) fn to_tokens_1(&self) -> impl IntoTokens {
        self.to_tokens(|(_, tp)| tp.to_tokens().into_token_stream2())
    }

    pub(crate) fn generate_sample_inputs(
        &self,
        mut g: GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        self.segments
            .iter()
            .map(|(_, v)| v.generate_sample_inputs(g.as_mut()))
            .collect()
    }
}

impl<T, P: ToTokens> MaybeWithTrailingToProgram<T, P> {
    pub(crate) fn to_tokens(
        &self,
        mut seg_to_tokens: impl FnMut(&T) -> TokenStream,
    ) -> impl IntoTokens {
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
            let seg = seg_to_tokens(seg);
            ts.extend([seg]);
        });

        if *trailing_comma {
            ts.extend([punct.into_token_stream2()]);
        }

        ts
    }
}

// should be erased to avoid `overflow evaluating the requirement`
// impl use<'_, T, P> + AnythingInProgram,
// Box<ValueOfErasedAnythingInProgram<dyn '_ + ErasedAnythingInProgram>>,

pub(crate) struct MaybeWithTrailingType<T>(pub Vec<T>);
pub(crate) struct MaybeWithTrailingTypeToProgram<T>(pub Vec<T>);

impl<T> MaybeWithTrailingType<T> {
    pub(crate) fn type_to_program<'a, SegTypeToProgram>(
        &'a self,
        mut ctx: crate::program::ProgramContext<'_, '_>,
        mut seg_type_to_program: impl FnMut(
            &'a T,
            crate::program::ProgramContext<'_, '_>,
        ) -> SegTypeToProgram,
    ) -> MaybeWithTrailingTypeToProgram<SegTypeToProgram> {
        MaybeWithTrailingTypeToProgram(
            self.0
                .iter()
                .map(|seg| seg_type_to_program(seg, ctx.as_mut()))
                .collect(),
        )
    }
}

impl<T, P: Punct> MaybeWithTrailing<T, P> {
    pub(crate) fn get_type<Out>(
        &self,
        seg_get_type: impl FnMut(&T) -> Out,
    ) -> MaybeWithTrailingType<Out> {
        MaybeWithTrailingType(self.segments.iter().map(seg_get_type).collect())
    }

    pub(crate) fn to_program_with_type<'a, TIP, Out>(
        &'a self,
        ty: &'a MaybeWithTrailingTypeToProgram<TIP>,
        ctx: crate::program::ProgramContext<'_, '_>,
        mut f: impl FnMut(&'a T, &'a TIP, crate::program::ProgramContext<'_, '_>) -> Out,
    ) -> MaybeWithTrailingToProgram<(&'a T, Out), TokenStream> {
        let mut ty = ty.0.iter();
        let res = self.to_program(ctx, |v, ctx| {
            let ty = ty.next().unwrap();
            let out = f(v, ty, ctx);
            (v, out)
        });

        assert!(ty.next().is_none());

        res
    }

    pub(crate) fn to_program<'a, Out>(
        &'a self,
        mut ctx: crate::program::ProgramContext<'_, '_>,
        mut f: impl FnMut(&'a T, crate::program::ProgramContext<'_, '_>) -> Out,
    ) -> MaybeWithTrailingToProgram<Out, TokenStream> {
        let Self {
            segments,
            trailing_comma,
            punct,
        } = self;

        let punct = punct.to_punct().into_token_stream2();

        MaybeWithTrailingToProgram {
            segments: segments.iter().map(|v| f(v, ctx.as_mut())).collect(),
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
