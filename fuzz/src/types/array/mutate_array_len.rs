use mutatis::{DefaultMutate, Generate, Mutate, mutators as m};

use crate::default_mutator::{DefaultMutateWithNoLimit, GenerateWithNoLimit, MutateWithNoLimit};

use super::ArrayLen;

impl DefaultMutate for ArrayLen {
    type DefaultMutate = ArrayLenMutator;
}

#[derive(Default)]
pub(crate) struct ArrayLenMutator;

impl Mutate<ArrayLen> for ArrayLenMutator {
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut ArrayLen,
    ) -> mutatis::Result<()> {
        let mut val = value.0 as u8;
        m::mrange::<u8>(ArrayLen::RANGE).mutate(mutations, &mut val)?;
        value.0 = val as _;
        Ok(())
    }
}

impl Generate<ArrayLen> for ArrayLenMutator {
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<ArrayLen> {
        m::mrange::<u8>(ArrayLen::RANGE)
            .generate(context)
            .map(|v| ArrayLen(v as _))
    }
}

impl MutateWithNoLimit for ArrayLenMutator {}
impl GenerateWithNoLimit for ArrayLenMutator {}
impl DefaultMutateWithNoLimit for ArrayLen {}
