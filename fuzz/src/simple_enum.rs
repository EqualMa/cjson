macro_rules! ignore_first {
    ($first:tt $($rest:tt)*) => {
        $($rest)*
    };
}

macro_rules! count {
    ($($t:tt)*) => {
        const { 0 $( + crate::simple_enum::ignore_first!($t 1) )* }
    };
}

macro_rules! define_indices {
    (@[$Ty:ty, $first_expr:expr]) => {
        // end
    };
    (@[$Ty:ty, $first_expr:expr] $First:ident $($VariantName:ident)*) => {
        pub(super) const $First: $Ty = $first_expr;
        crate::simple_enum::define_indices! {
            @[$Ty, $first_expr + 1]
            $($VariantName)*
        }
    };
    ($Ty:ty, $($VariantName:ident)*) => {
        crate::simple_enum::define_indices! {
            @[$Ty, 0]
            $($VariantName)*
        }
    };
}

macro_rules! UnboxedVariantType {
    ({ $field:ident : $($rest:tt)* }) => {
        crate::simple_enum::UnboxedVariantType![
            ($($rest)*)
        ]
    };
    ((Box < $Ty:ty > $(,)?)) => {
        $Ty
    };
    ((Box << $($rest:tt)+)) => {
        crate::simple_enum::UnboxedVariantType![
            (Box < <$($rest)+)
        ]
    };
    (($Ty:ty $(,)?)) => {
        $Ty
    };
}

macro_rules! maybe_boxed {
    ((Box << $($rest:tt)+), $v:expr) => {
        Box::new($v)
    };
    ((Box<$Ty:ty>), $v:expr) => {
        Box::new($v)
    };
    (($Ty:ty), $v:expr) => {
        $v
    };
}

macro_rules! maybe_boxed_variant_value {
    ($EnumName:ident :: $VariantName:ident ($($VariantBody:tt)*) $v:expr) => {
        $EnumName::$VariantName(crate::simple_enum::maybe_boxed!(($($VariantBody)*), $v))
    };
    ($EnumName:ident :: $VariantName:ident { $field:ident : $($VariantBody:tt)* } $v:expr) => {
        $EnumName::$VariantName { $field: crate::simple_enum::maybe_boxed!(($($VariantBody)*), $v) }
    };
}

macro_rules! EnumVariantPattern {
    ($EnumName:ident :: $VariantName:ident ($($VariantBody:tt)*) $pat:pat) => {
        $EnumName::$VariantName($pat)
    };
    ($EnumName:ident :: $VariantName:ident { $field:ident : $($VariantBody:tt)* } $pat:pat) => {
        $EnumName::$VariantName { $field: $pat }
    };
}

macro_rules! DefaultMutator {
    ([] $Ty:ty) => {
        $Ty
    };
    ([$($Wrapper:tt)+] $Ty:ty) => {
        $($Wrapper)+ <$Ty>
    };
}

macro_rules! default_mutator {
    ([] $v:expr) => {
        $v
    };
    ([$($Wrapper:tt)+] $v:expr) => {
        $($Wrapper)+ ::new ($v)
    };
}

macro_rules! define_struct_mutator {
    (
        vis {$vis:vis}
        name {$Mutator:ident}
        impl_generics {$($impl_generics:tt)*}
        where_clause {$($where_clause:tt)*}
        fields {$({$field:ident})*}
        fields_ty {$({
            $FieldTy:ty
        })*}
    ) => {
        $vis struct $Mutator<$($impl_generics)*>
        where $($where_clause)*
        {$(
            $field: $FieldTy,
        )*}
    };
    (
        vis {$vis:vis}
        name {$Mutator:ident}
        impl_generics {$($impl_generics:tt)*}
        where_clause {$($where_clause:tt)*}
        fields {$({$field:literal})*}
        fields_ty {$({
            $FieldTy:ty
        })*}
    ) => {
        $vis struct $Mutator<$($impl_generics)*>
        ($($FieldTy)*)
        where $($where_clause)* ;
    };
}

macro_rules! impl_mutate_for_simple_enum {
    ({
        $vis:vis enum $EnumName:ident { $(
            $VariantName:ident $VariantBody:tt
        ),+ $(,)? }
        $(impl_generics![$($impl_generics:tt)*];)?
        $(type_generics![$($type_generics:tt)*];)?
        $(where_clause![$($where_clause:tt)*];)?
        $(DefaultMutateWrapper![$($DefaultMutateWrapper:tt)*];)?
        $(before_mutate![$($before_mutate:tt)*];)?
        $(before_generate![$($before_generate:tt)*];)?
    }) => {
        crate::simple_enum::impl_mutate_for_simple_enum! {@{
            $vis enum $EnumName {$({
                VariantName $VariantName
                VariantBody $VariantBody
            })+}
            impl_generics![$($($impl_generics)*)?];
            type_generics![$($($type_generics)*)?];
            where_clause![$($($where_clause)*)?];
            DefaultMutateWrapper![$($($DefaultMutateWrapper)*)?];
            before_mutate![$($($before_mutate)*)?];
            before_generate![$($($before_generate)*)?];
        }}
    };
    (@{
        $vis:vis enum $EnumName:ident { $({
            VariantName $VariantName:ident
            VariantBody $VariantBody:tt
        })+ }
        impl_generics![$($impl_generics:tt)*];
        type_generics![$($type_generics:tt)*];
        where_clause![$($where_clause:tt)*];
        DefaultMutateWrapper!$DefaultMutateWrapper:tt;
        before_mutate![$($($before_mutate:tt)+)?];
        before_generate![$($($before_generate:tt)+)?];
    }) => { const _: () = {
        use crate::simple_enum::{UnboxedVariantType, maybe_boxed, maybe_boxed_variant_value, EnumVariantPattern, DefaultMutator};

        impl<$($impl_generics)*> crate::default_mutator::DefaultMutateWithLimit for $EnumName<$($type_generics)*>
        where $($where_clause)*
        {
            type DefaultMutateWithLimit = DefaultMutator![$DefaultMutateWrapper Mutator<$($type_generics)*>];
        }

        $vis struct Mutator<$($impl_generics)*>
        where $($where_clause)*
        {$(
            $VariantName: <UnboxedVariantType![$VariantBody] as crate::default_mutator::DefaultMutateWithLimit>::DefaultMutateWithLimit,
        )+}

        impl<$($impl_generics)*> ::core::default::Default for Mutator<$($type_generics)*>
        where $($where_clause)*
        {
            fn default() -> Self {
                Self {$(
                    $VariantName: ::core::default::Default::default(),
                )+}
            }
        }

        mod _indices {
            crate::simple_enum::define_indices! {::core::primitive::u32, $($VariantName)+}
        }

        mod _variant_count {
            pub(super) const VALUE: u32 = crate::simple_enum::count!($($VariantName)+);
        }

        impl<$($impl_generics)*> crate::default_mutator::MutateWithLimit<$EnumName<$($type_generics)*>> for Mutator<$($type_generics)*>
        where $($where_clause)*
        {
            fn mutate_with_limit(
                &mut self,
                limit: &mut crate::default_mutator::Limit,
                mutations: &mut ::mutatis::Candidates,
                value: &mut $EnumName<$($type_generics)*>,
            ) -> ::mutatis::Result<()> {
                $($($before_mutate)+ {$EnumName, self, limit, mutations, value})?

                let _variant_index: ::core::primitive::u32 = match value {$(
                    $EnumName::$VariantName { .. } => _indices::$VariantName,
                )+};
                mutations.mutation_group(_variant_count::VALUE - 1, |ctx, _which| {
                    let _target = if _which >= _variant_index {
                        _which + 1
                    } else {
                        _which
                    };
                    match _target {
                        $(
                        _indices::$VariantName =>
                            *value = maybe_boxed_variant_value!($EnumName::$VariantName $VariantBody
                                <_ as crate::default_mutator::GenerateWithLimit<_>>::generate_with_limit(
                                    &mut self.$VariantName,
                                    limit,
                                    ctx,
                                )?
                            ),
                        )+
                        _ => unreachable!(),
                    }

                    Ok(())
                })?;
                match value {$(
                    EnumVariantPattern![$EnumName::$VariantName $VariantBody field0] => {
                        self.$VariantName.mutate_with_limit(limit, mutations, field0)?
                    }
                )+}
                Ok(())
            }
        }

        impl<$($impl_generics)*> crate::default_mutator::GenerateWithLimit<$EnumName<$($type_generics)*>> for Mutator<$($type_generics)*>
        where $($where_clause)*
        {
            fn generate_with_limit(
                &mut self,
                limit: &mut crate::default_mutator::Limit,
                cx: &mut ::mutatis::Context,
            ) -> ::mutatis::Result<$EnumName<$($type_generics)*>> {
                $($($before_generate)+ {$EnumName, self, limit, cx})?
                Ok(match cx.rng().gen_index(_variant_count::VALUE as usize).map(|v| v as ::core::primitive::u32) {
                    $(
                    Some(_indices::$VariantName) => maybe_boxed_variant_value!($EnumName::$VariantName $VariantBody
                        <_ as crate::default_mutator::GenerateWithLimit<_>>::generate_with_limit(
                            &mut self.$VariantName,
                            limit,
                            cx,
                        )?
                    ),
                    )+
                    _ => unreachable!(),
                })
            }
        }
    }; };
    ({
        $vis:vis struct $ItemName:ident $ItemBody:tt
        $(impl_generics![$($impl_generics:tt)*];)?
        $(type_generics![$($type_generics:tt)*];)?
        $(where_clause![$($where_clause:tt)*];)?
    }) => {
        impl_mutate_for_simple_enum! {@{
            $vis struct $ItemName $ItemBody
            impl_generics![$($($impl_generics)*)?];
            type_generics![$($($type_generics)*)?];
            where_clause![$($($where_clause)*)?];
        }}
    };
    (@{
        $vis:vis struct $ItemName:ident {
            $($field:tt : $FieldTy:ty),* $(,)?
        }
        impl_generics![$($impl_generics:tt)*];
        type_generics![$($type_generics:tt)*];
        where_clause![$($where_clause:tt)*];
    }) => { const _: () = {
        use crate::simple_enum::{UnboxedVariantType, maybe_boxed, maybe_boxed_variant_value};

        impl<$($impl_generics)*> crate::default_mutator::DefaultMutateWithLimit for $ItemName<$($type_generics)*>
        where $($where_clause)*
        {
            type DefaultMutateWithLimit = Mutator<$($type_generics)*>;
        }

        crate::simple_enum::define_struct_mutator! {
            vis {$vis}
            name {Mutator}
            impl_generics {$($impl_generics)*}
            where_clause {$($where_clause)*}
            fields {$({$field})*}
            fields_ty {$({
                <$FieldTy as crate::default_mutator::DefaultMutateWithLimit>::DefaultMutateWithLimit
            })*}
        }

        impl<$($impl_generics)*> ::core::default::Default for Mutator<$($type_generics)*>
        where $($where_clause)*
        {
            fn default() -> Self {
                Self {$(
                    $field: ::core::default::Default::default(),
                )+}
            }
        }

        impl<$($impl_generics)*> crate::default_mutator::MutateWithLimit<$ItemName<$($type_generics)*>> for Mutator<$($type_generics)*>
        where $($where_clause)*
        {
            fn mutate_with_limit(
                &mut self,
                limit: &mut crate::default_mutator::Limit,
                mutations: &mut ::mutatis::Candidates,
                value: &mut $ItemName<$($type_generics)*>,
            ) -> ::mutatis::Result<()> {
                $(
                    () = self.$field.mutate_with_limit(limit, mutations, &mut value.$field)?;
                )+
                Ok(())
            }
        }

        impl<$($impl_generics)*> crate::default_mutator::GenerateWithLimit<$ItemName<$($type_generics)*>> for Mutator<$($type_generics)*>
        where $($where_clause)*
        {
            fn generate_with_limit(
                &mut self,
                limit: &mut crate::default_mutator::Limit,
                cx: &mut ::mutatis::Context,
            ) -> ::mutatis::Result<$ItemName<$($type_generics)*>> {
                Ok($ItemName {$(
                    $field: self.$field.generate_with_limit(limit, cx)?,
                )*})
            }
        }
    }; };
}

macro_rules! define_simple_enum {
    (
        $(#$attr:tt)*
        $vis:vis enum $EnumName:ident $enum_body:tt
    ) => {
        $(#$attr)*
        $vis enum $EnumName $enum_body

        crate::simple_enum::impl_mutate_for_simple_enum! {{
            $vis enum $EnumName $enum_body
        }}
    };
}

pub(crate) use {
    DefaultMutator, EnumVariantPattern, UnboxedVariantType, count, default_mutator, define_indices,
    define_simple_enum, define_struct_mutator, ignore_first, impl_mutate_for_simple_enum,
    maybe_boxed, maybe_boxed_variant_value,
};
