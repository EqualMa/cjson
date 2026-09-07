use core::fmt::Display;

pub(crate) struct MsgChainBadType<V, To>(pub V, pub To);

impl<V: Display, To: Display> Display for MsgChainBadType<V, To> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self(value, to) = self;
        write!(f, "cannot chain {value} to {to}")
    }
}
