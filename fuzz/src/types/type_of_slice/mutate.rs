use mutatis::{Candidates, Generate, Mutate};

use crate::{
    default_mutator::{
        ByRef, DefaultMutateWithLimit, GenerateWithLimit, MutateLimitWith, MutateRef,
        MutateWithLimit,
    },
    utils::impl_many,
    values::{Value, ValueSized},
};

impl_many!({
    {
        {
            use super::ValueOfSlice as VALUES;
        }
        {
            use super::super::type_of_vec::ValueOfVec as VALUES;
        }
    }
    impl<V: ValueSized> DefaultMutateWithLimit for VALUES<V> {
        type DefaultMutateWithLimit =
            MutateValues<<V::Type as DefaultMutateWithLimit>::DefaultMutateWithLimit>;
    }

    #[derive(Default)]
    pub(crate) struct MutateValues<MT> {
        ty_item: MT,
    }

    impl<MT: MutateWithLimit<V::Type>, V: ValueSized> MutateWithLimit<VALUES<V>> for MutateValues<MT> {
        fn mutate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut VALUES<V>,
        ) -> mutatis::Result<()> {
            if !mutations.shrink() {
                let ty_item_original: V::Type = value.ty_item.clone();

                () = MutateLimitWith::new(MutateRef(ByRef(&mut self.ty_item)))
                    .map(
                        |cx,
                         (limit, ty_item): &mut (
                            &mut crate::default_mutator::Limit,
                            &mut V::Type,
                        )| {
                            if **ty_item == ty_item_original {
                                return Ok(());
                            }

                            // ty_item was mutated
                            value.values = VALUES::generate_values(&**ty_item, limit.clone(), cx)?;

                            Ok(())
                        },
                    )
                    .mutate(mutations, &mut (limit, &mut value.ty_item))?;
            }

            value.mutate_without_mutating_type(limit, mutations)
        }
    }

    impl<MT: GenerateWithLimit<V::Type>, V: ValueSized> GenerateWithLimit<VALUES<V>>
        for MutateValues<MT>
    {
        fn generate_with_limit(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            cx: &mut mutatis::Context,
        ) -> mutatis::Result<VALUES<V>> {
            let ty_item = self.ty_item.generate_with_limit(limit, cx)?;

            let values = VALUES::generate_values(&ty_item, limit.clone(), cx)?;

            Ok(VALUES { ty_item, values })
        }
    }

    impl<V: ValueSized> VALUES<V> {
        pub(crate) fn impl_mutate_without_mutating_type(
            &mut self,
            limit: &mut crate::default_mutator::Limit,
            mutations: &mut Candidates<'_>,
        ) -> ::mutatis::Result<()> {
            let mut limit = limit.clone();
            _ = limit.acquire();
            ::mutatis::mutators::vec(MutateWithoutMutatingType {
                ty: &self.ty_item,
                limit: &limit,
            })
            .mutate(mutations, &mut self.values)
        }
    }
});

/// Will decrease cloned limit when generate;
struct MutateWithoutMutatingType<'a, T = ()> {
    ty: T,
    limit: &'a crate::default_mutator::Limit,
}

impl<V: Value, T> Mutate<V> for MutateWithoutMutatingType<'_, T> {
    fn mutate(&mut self, mutations: &mut Candidates<'_>, value: &mut V) -> mutatis::Result<()> {
        let ref mut limit = self.limit.clone();
        value.mutate_without_mutating_type(limit, mutations)
    }
}

impl<V: Value> Generate<V> for MutateWithoutMutatingType<'_, &'_ V::Type> {
    fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<V> {
        let ref mut limit = self.limit.clone();
        V::generate_value_of_type(self.ty, limit, context)
    }
}
