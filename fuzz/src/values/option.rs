use std::borrow::Cow;

use typed_quote::{IntoTokens, quote};

use crate::{
    default_mutator::Limit,
    program::ProgramContext,
    types::{DynTokens, Type, TypeInProgram, TypeNonGeneric, TypeOfOption, WrapInnerType as _},
    utils::my_cow::MyCow,
    values::{
        Value, ValueInProgram, ValueInProgramSized, ValueNotFromInput, ValueNotFromInputSized,
        ValueSized,
    },
};

use super::ValueOfOption;

impl TypeOfOption<()> {
    pub(crate) const WRAP_INNER_TYPE: DynTokens = &quote!(Option);
}

impl<V: ValueSized> ValueOfOption<V> {
    fn ty_some(&self) -> Cow<'_, V::Type> {
        match self {
            ValueOfOption::Some(val) => Cow::Owned(val.ty()),
            ValueOfOption::None { ty_some } => Cow::Borrowed(ty_some),
        }
    }
}

pub(crate) enum ValueOfOptionToProgram<T, V> {
    None { ty_some: T },
    Some(V),
}

impl<T: TypeInProgram, V: ValueInProgramSized> ValueInProgram for ValueOfOptionToProgram<T, V> {
    fn ty(&self) -> impl IntoTokens {
        let ty_inner = match self {
            Self::None { ty_some } => typed_quote::Either::A(ty_some.to_ty()),
            Self::Some(value) => typed_quote::Either::B(value.ty()),
        };
        TypeOfOption::WRAP_INNER_TYPE.wrap_inner_type(ty_inner)
    }
    impl_to_expr_of_pointer! {}

    fn to_serde_expr(&self) -> impl IntoTokens {
        match self {
            ValueOfOptionToProgram::None { .. } => {
                quote!(::cjson::values::Null).into_token_stream2()
            }
            ValueOfOptionToProgram::Some(val) => val.to_serde_expr().into_token_stream2(),
        }
    }

    type TypeNonGeneric = TypeOfOption<V::TypeNonGeneric>;
    fn generate_sample_inputs(
        &self,
        TypeOfOption(ty_some): &Self::TypeNonGeneric,
        g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        match self {
            ValueOfOptionToProgram::None { ty_some: _ } => Ok(()),
            ValueOfOptionToProgram::Some(val) => val.generate_sample_inputs(ty_some, g),
        }
    }
}

impl<T: TypeInProgram, V: ValueInProgramSized> ValueInProgramSized
    for ValueOfOptionToProgram<T, V>
{
    fn to_expr(&self) -> impl IntoTokens {
        match self {
            Self::None { ty_some } => {
                let ty_some = ty_some.to_ty();
                quote!( None::<#ty_some> ).into_token_stream2()
            }
            Self::Some(val) => {
                let val = val.to_expr();
                quote!( Some(#val) ).into_token_stream2()
            }
        }
    }
}

impl<V: ValueSized> Value for ValueOfOption<V> {
    type Type = TypeOfOption<V::Type>;

    fn ty(&self) -> Self::Type {
        TypeOfOption(self.ty_some().into_owned())
    }

    fn arbitrary_value_of_type(
        TypeOfOption(ty_some): &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Ok(if u.arbitrary()? {
            Self::Some(V::arbitrary_value_of_type(ty_some, u)?)
        } else {
            Self::None {
                ty_some: ty_some.clone(),
            }
        })
    }

    fn generate_value_of_type(
        TypeOfOption(ty_some): &Self::Type,
        limit: &mut Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        let allow_some = limit.acquire().is_ok();
        Ok(if allow_some && cx.rng().gen_bool() {
            Self::Some(V::generate_value_of_type(ty_some, limit, cx)?)
        } else {
            Self::None {
                ty_some: ty_some.clone(),
            }
        })
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        let allow_mutation = !limit.limited() || matches!(self, Self::Some(_));

        if allow_mutation {
            () = mutations.mutation(|cx| {
                match self {
                    Self::Some(v) => *self = Self::None { ty_some: v.ty() },
                    Self::None { ty_some } => {
                        limit.acquire().expect("already checked allow_mutation");
                        *self = Self::Some(V::generate_value_of_type(ty_some, limit, cx)?);
                    }
                }
                Ok(())
            })?;
        }

        if let Self::Some(v) = self {
            () = v.mutate_without_mutating_type(limit, mutations)?;
        }

        Ok(())
    }

    impl_pointer_value_to_program! {'_, V}
}

impl<V: ValueSized> ValueSized for ValueOfOption<V> {
    type TypeSized = Self::Type;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V> + ValueInProgramSized<TypeNonGeneric = <Self::Type as Type>::NonGeneric>
    {
        let ty_some = &ty.0;
        match self {
            ValueOfOption::Some(v) => {
                ValueOfOptionToProgram::Some(v.value_sized_to_program(ty_some, ctx))
            }
            ValueOfOption::None { ty_some: _ } => ValueOfOptionToProgram::None {
                ty_some: MyCow::Borrowed(ty_some),
            },
        }
    }
}

impl<V: ValueNotFromInputSized> ValueNotFromInput for ValueOfOption<V> {
    type TypeNonGeneric = TypeOfOption<V::TypeNonGeneric>;
    fn is_unreachable(&self) -> bool {
        match self {
            ValueOfOption::Some(v) => v.is_unreachable(),
            ValueOfOption::None { ty_some: _ } => false,
        }
    }

    impl_pointer_value_not_from_input_to_into_tokens! {}
}

impl<V: ValueNotFromInputSized> ValueNotFromInputSized for ValueOfOption<V> {
    type TypeNonGenericSized = Self::TypeNonGeneric;
    fn value_not_from_input_sized_to_program(
        &self,
    ) -> impl ValueInProgramSized<TypeNonGeneric = Self::TypeNonGenericSized> {
        match self {
            ValueOfOption::Some(v) => {
                ValueOfOptionToProgram::Some(v.value_not_from_input_sized_to_program())
            }
            ValueOfOption::None { ty_some } => ValueOfOptionToProgram::None {
                ty_some: ty_some.type_non_generic_to_program(),
            },
        }
    }
}
