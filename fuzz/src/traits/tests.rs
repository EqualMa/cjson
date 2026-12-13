use mutatis::{DefaultMutate, Generate, Mutate};

use crate::{
    default_mutator::{DefaultMutateWithLimit, Limit, MutatorWithLimit, ValueWithConstLimit},
    types::{Type, TypeOfString},
};

use super::{IntoJson, Trait};

type TY = <<IntoJson as Trait>::Types as Type>::NonGeneric;

const LIMIT: usize = 2usize.pow(10);
// const LIMIT: usize = 1;

const MAX_SEED: u64 = 4;

#[test]
fn generate_should_not_stack_overflow() {
    for i in 0..=MAX_SEED {
        eprintln!("test {i}");
        generate_should_not_stack_overflow_with_seed(i)
    }
}
fn generate_should_not_stack_overflow_with_seed(seed: u64) {
    let mut session = mutatis::Session::new().seed(seed);
    let mutator = <<TY as DefaultMutateWithLimit>::DefaultMutateWithLimit>::default();
    let mut mutator = MutatorWithLimit::new(Limit::new(LIMIT), mutator);
    let ty: TY = session.generate_with::<TY>(&mut mutator).unwrap();

    dbg!(ty);
}

#[derive(Debug, ::mutatis::Mutate)]
struct TYWithDefault(ValueWithConstLimit<TY, LIMIT>);

impl Default for TYWithDefault {
    fn default() -> Self {
        Self(TY::String(Box::new(TypeOfString)).into())
    }
}

#[test]
fn default_should_not_stack_overflow() {
    _ = TYWithDefault::default();
    _ = <TYWithDefault as DefaultMutate>::DefaultMutate::default();
}

#[test]
fn mutate_should_not_stack_overflow() {
    for i in 0..=MAX_SEED {
        eprintln!("test {i}");
        mutate_should_not_stack_overflow_with_seed(i)
    }
}
fn mutate_should_not_stack_overflow_with_seed(seed: u64) {
    let mut session = mutatis::Session::new().seed(seed);

    #[derive(Default)]
    struct GenerateWithMutate<T>(T);
    impl<M: Mutate<T>, T> Mutate<T> for GenerateWithMutate<M> {
        fn mutate(
            &mut self,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut T,
        ) -> mutatis::Result<()> {
            self.0.mutate(mutations, value)
        }
        fn mutation_count(&self, value: &T, shrink: bool) -> Option<u32> {
            self.0.mutation_count(value, shrink)
        }
    }

    impl<M: Mutate<T>, T: Default> Generate<T> for GenerateWithMutate<M> {
        fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<T> {
            self.0.generate_via_mutate(context, 1)
        }
    }

    let ty: TYWithDefault = session
        .generate_with::<TYWithDefault>(&mut GenerateWithMutate::<
            <TYWithDefault as DefaultMutate>::DefaultMutate,
        >::default())
        .unwrap();

    dbg!(ty);
}
