use core::fmt;

use arbitrary::Arbitrary;

pub(crate) trait CommonTraits: Clone + fmt::Debug + for<'a> Arbitrary<'a> {}

impl<T: Clone + fmt::Debug + for<'a> Arbitrary<'a>> CommonTraits for T {}
