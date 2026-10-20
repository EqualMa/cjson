use mutatis::{DefaultMutate, Generate, Mutate};

use crate::utils::impl_many;

use super::maybe_with_trailing_punct::{
    Comma, MaybeWithTrailingComma, MaybeWithTrailingMutator, MaybeWithTrailingSemicolon, Semicolon,
};

impl_many!({
    {
        {
            use super::MacroJsonArray as ARR_OR_OBJ;
            type INNER = MaybeWithTrailingComma<super::MacroJsonArraySegment>;
            type InnerMutator = MaybeWithTrailingMutator<super::MacroJsonArraySegment, Comma>;
        }
        {
            use super::MacroJsonObject as ARR_OR_OBJ;
            type INNER = MaybeWithTrailingSemicolon<super::MacroJsonObjectSegment>;
            type InnerMutator = MaybeWithTrailingMutator<super::MacroJsonObjectSegment, Semicolon>;
        }
    }

    #[derive(Default)]
    pub(crate) struct DefaultMutator(Box<InnerMutator>);

    impl DefaultMutate for ARR_OR_OBJ {
        type DefaultMutate = DefaultMutator;
    }

    impl Mutate<ARR_OR_OBJ> for DefaultMutator {
        fn mutate(
            &mut self,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut ARR_OR_OBJ,
        ) -> mutatis::Result<()> {
            self.0.mutate(mutations, &mut value.0)
        }
        fn mutation_count(&self, value: &ARR_OR_OBJ, shrink: bool) -> Option<u32> {
            self.0.mutation_count(&value.0, shrink)
        }
    }

    impl Generate<ARR_OR_OBJ> for DefaultMutator {
        fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<ARR_OR_OBJ> {
            self.0.generate(context).map(ARR_OR_OBJ)
        }
    }
});
