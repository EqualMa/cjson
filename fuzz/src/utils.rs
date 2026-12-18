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

macro_rules! wrap_mutator {
    (
        $(mutate_generics![$($mutate_generics:tt)*],)?
        $(generate_generics![$($generate_generics:tt)*],)?
        | $self_:ident : $MutatorTy:ty | $mutator:expr ,
        ValueType![$ValueTy:ty],
        |$mut_value:pat_param| $mut_value_into:expr,
        |$ref_value:pat_param| $ref_value_into:expr,
        $into_value:expr $(,)?
    ) => {
        impl $(<$($mutate_generics)*>)? ::mutatis::Mutate<$ValueTy> for $MutatorTy {
            fn mutate(
                &mut $self_,
                mutations: &mut mutatis::Candidates<'_>,
                $mut_value: &mut $ValueTy,
            ) -> mutatis::Result<()> {
                $mutator.mutate(mutations, $mut_value_into)
            }
            fn mutation_count(&$self_, $ref_value: &$ValueTy, shrink: bool) -> Option<u32> {
                $mutator.mutation_count($ref_value_into, shrink)
            }
        }

        impl $(<$($generate_generics)*>)? ::mutatis::Generate<$ValueTy> for $MutatorTy {
            fn generate(&mut $self_, context: &mut mutatis::Context) -> mutatis::Result<$ValueTy> {
                $mutator.generate(context).map($into_value)
            }
        }
    };
}

pub(crate) use wrap_mutator;

pub(crate) mod mutate;
pub(crate) mod my_cow;
