use mutatis::{DefaultMutate, Generate, Mutate, mutators as m};

use crate::{
    default_mutator::{
        ByRef, DefaultMutateWithLimit, GenerateWithLimit, Limit, MutateLimitWith, MutateRef,
        MutateWithLimit,
    },
    types::array::ArrayLen,
    values::Value,
};

use super::ValueOfArrayTopLevelNotFromInput;

#[derive(Default)]
pub struct MutateValueOfArray<MT, MV> {
    ty_item: MT,
    value: MV,
}

impl<V: Value> DefaultMutateWithLimit for ValueOfArrayTopLevelNotFromInput<V> {
    type DefaultMutateWithLimit = MutateValueOfArray<
        <<V as Value>::Type as DefaultMutateWithLimit>::DefaultMutateWithLimit,
        <V as DefaultMutateWithLimit>::DefaultMutateWithLimit,
    >;
}

impl<MT: MutateWithLimit<V::Type>, MV: MutateWithLimit<V>, V: Value>
    MutateWithLimit<ValueOfArrayTopLevelNotFromInput<V>> for MutateValueOfArray<MT, MV>
{
    fn mutate_with_limit(
        &mut self,
        limit: &mut Limit,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut ValueOfArrayTopLevelNotFromInput<V>,
    ) -> mutatis::Result<()> {
        if !mutations.shrink() {
            let ty_item_original: V::Type = value.ty_item.clone();
            let array_len_original: usize = value.values.len();
            let array_len_original = ArrayLen::new(array_len_original)
                .expect("existing ValueOfArrayTopLevelNotFromInput.values.len() should be valid");

            () = m::tuple2(
                MutateLimitWith::new(MutateRef(ByRef(&mut self.ty_item))),
                <<ArrayLen as DefaultMutate>::DefaultMutate>::default(),
            )
            .map(
                |cx, ((limit, ty_item), array_len): &mut ((&mut Limit, &mut V::Type), ArrayLen)| {
                    if **ty_item == ty_item_original {
                        if array_len.0 == array_len_original.0 {
                            return Ok(());
                        }
                    } else {
                        // ty_item was mutated
                        value.values = Vec::new();
                    }

                    let values_original: Vec<V> = std::mem::take(&mut value.values);

                    let ty_item: &V::Type = &*ty_item;
                    value.values = values_original
                        .into_iter()
                        .map(Some::<V>)
                        .chain(std::iter::repeat_with(|| None))
                        .map(|original| {
                            if let Some(original) = original {
                                return Ok(original);
                            }
                            let ref mut limit = limit.clone();
                            V::generate_value_of_type(ty_item, limit, cx)
                        })
                        .take(array_len.0)
                        .collect::<Result<_, _>>()?;

                    Ok(())
                },
            )
            .mutate(
                mutations,
                &mut ((limit, &mut value.ty_item), array_len_original),
            )?;
        }

        () = value
            .values
            .iter_mut()
            .map(|v| v.mutate_without_mutating_type(limit, mutations))
            .collect::<mutatis::Result<()>>()?;

        Ok(())
    }
}

impl<MT: GenerateWithLimit<V::Type>, MV: MutateWithLimit<V>, V: Value>
    GenerateWithLimit<ValueOfArrayTopLevelNotFromInput<V>> for MutateValueOfArray<MT, MV>
{
    fn generate_with_limit(
        &mut self,
        limit: &mut Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<ValueOfArrayTopLevelNotFromInput<V>> {
        let ty_item = self.ty_item.generate_with_limit(limit, cx)?;

        let array_len = <<ArrayLen as DefaultMutate>::DefaultMutate>::default().generate(cx)?;

        let values = (0..array_len.0)
            .map(|_| {
                let ref mut limit = limit.clone();
                V::generate_value_of_type(&ty_item, limit, cx)
            })
            .collect::<Result<_, _>>()?;

        Ok(ValueOfArrayTopLevelNotFromInput { ty_item, values })
    }
}
