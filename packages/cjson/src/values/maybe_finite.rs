use core::fmt;

use crate::utils::impl_many;

use super::Finite;

pub trait Sealed {}
pub trait MaybeFinite: Sealed + Sized {
    fn try_into_finite(self) -> Result<Finite<Self>, NotFinite<Self>>;
}

#[derive(Debug)]
pub struct NotFinite<T>(T);

impl<T: fmt::Debug> fmt::Display for NotFinite<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not finite", self.0)
    }
}

impl<T: fmt::Debug> core::error::Error for NotFinite<T> {}

impl_many!({
    {
        {
            use f32 as FLOAT;
            fn try_into_finite(v: FLOAT) -> Option<Finite<FLOAT>> {
                Finite::new_f32(v)
            }
        }
        {
            use f64 as FLOAT;
            fn try_into_finite(v: FLOAT) -> Option<Finite<FLOAT>> {
                Finite::new_f64(v)
            }
        }
    }

    impl Sealed for FLOAT {}
    impl MaybeFinite for FLOAT {
        fn try_into_finite(self) -> Result<Finite<Self>, NotFinite<Self>> {
            if let Some(v) = try_into_finite(self) {
                Ok(v)
            } else {
                Err(NotFinite(self))
            }
        }
    }
});
