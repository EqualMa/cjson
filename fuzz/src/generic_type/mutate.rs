use mutatis::DefaultMutate;

use crate::utils::mutate::{JustGenerate, NeverMutate};

use super::{DefineBounds, GenericType, InputTypesOfGeneric};

impl<B: DefineBounds> DefaultMutate for GenericType<B> {
    type DefaultMutate = NeverMutate<GenGenericType>;
}

#[derive(Default)]
pub(crate) struct GenGenericType;

impl<B: DefineBounds> JustGenerate<GenericType<B>> for GenGenericType {
    fn just_generate(&mut self) -> GenericType<B> {
        <GenericType<B>>::new()
    }
}

impl<B: DefineBounds> DefaultMutate for InputTypesOfGeneric<B> {
    type DefaultMutate = NeverMutate<GenInputTypesOfGeneric>;
}

#[derive(Default)]
pub(crate) struct GenInputTypesOfGeneric;

impl<B: DefineBounds> JustGenerate<InputTypesOfGeneric<B>> for GenInputTypesOfGeneric {
    fn just_generate(&mut self) -> InputTypesOfGeneric<B> {
        InputTypesOfGeneric(<GenericType<B>>::new())
    }
}
