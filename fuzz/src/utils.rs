macro_rules! impl_many {
    ($impl:tt $(<__>)? $Trait:ident $for:tt each_of![$($Ty:ty),+ $(,)?] $body:tt) => {
        $(
            $impl $Trait $for $Ty $body
        )+
    };
    (
        type $T:ident = each_of! $each_of:tt;

        $($rest:tt)*
    ) => {
        $crate::utils::impl_many! {
            @impl_type $T $each_of
            {$($rest)*}
        }
    };
    (@impl_type $T:ident [$($Ty:ty),+ $(,)?] $rest:tt ) => {$(
        const _: () = {
            type $T = $Ty;
            const _: () = $rest;
        };
    )+};
    ({
        $defs:tt
        $($imps:tt)*
    }) => {
        crate::utils::impl_many! {
            @__defs
            $defs
            {$($imps)*}
        }
    };
    (@__defs { $($(#$def_attr:tt)* {$($defs:tt)*})+ } $imps:tt) => {
        $(
            $(#$def_attr)*
            const _: () = {
                $($defs)*

                crate::utils::impl_many! {
                    @__unwrap $imps
                }
            };
        )+
    };
    (@__unwrap {$($t:tt)*}) => {
        $($t)*
    }
}

pub(crate) use impl_many;
