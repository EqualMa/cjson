use mutatis::{DefaultMutate, Generate, Mutate, mutators as m};

use super::{FiniteFloat, Float};

/// A mutator for the [`FiniteFloat`] type.
#[derive(Default)]
pub(crate) struct FiniteFloatMutator<MutatorT0 = <Float as DefaultMutate>::DefaultMutate> {
    field0: MutatorT0,
    _private: (),
}

impl<MutatorT0> FiniteFloatMutator<MutatorT0> {
    pub fn new(field0: MutatorT0) -> Self {
        Self {
            field0,
            _private: (),
        }
    }

    fn mutator(
        &mut self,
    ) -> m::Map<
        &mut MutatorT0,
        impl Clone + Copy + Fn(&mut mutatis::Context, &mut Float) -> mutatis::Result<()>,
    >
    where
        MutatorT0: Mutate<Float>,
    {
        self.field0.by_ref().map(ensure_finite)
    }
}

fn ensure_finite(cx: &mut mutatis::Context, v: &mut Float) -> mutatis::Result<()> {
    if !v.is_finite() {
        let rng = cx.rng();
        match v {
            Float::F32(v) => {
                while !v.is_finite() {
                    *v = rng.gen_f32()
                }
            }
            Float::F64(v) => {
                while !v.is_finite() {
                    *v = rng.gen_f64()
                }
            }
        }
    }

    debug_assert!(v.is_finite());

    Ok(())
}

impl<MutatorT0> Mutate<FiniteFloat> for FiniteFloatMutator<MutatorT0>
where
    MutatorT0: Mutate<Float>,
{
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates,
        value: &mut FiniteFloat,
    ) -> mutatis::Result<()> {
        self.mutator().mutate(mutations, &mut value.0)
    }
    #[inline]
    fn mutation_count(&self, value: &FiniteFloat, shrink: bool) -> core::option::Option<u32> {
        // m::Map doesn't change the mutation_count
        self.field0.mutation_count(&value.0, shrink)
    }
}
impl DefaultMutate for FiniteFloat {
    type DefaultMutate = FiniteFloatMutator;
}
impl<MutatorT0> Generate<FiniteFloat> for FiniteFloatMutator<MutatorT0>
where
    MutatorT0: Mutate<Float> + Generate<Float>,
{
    fn generate(&mut self, cx: &mut mutatis::Context) -> mutatis::Result<FiniteFloat> {
        self.mutator().generate(cx).map(FiniteFloat)
    }
}
