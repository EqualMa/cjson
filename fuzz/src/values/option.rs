use std::borrow::Cow;

use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, quote};

use crate::{
    program::ProgramContext,
    types::{Type, TypeNonGeneric, TypeOfOption},
    values::{Value, ValueNotFromInput},
};

use super::ValueOfOption;

impl<V: Value> ValueOfOption<V> {
    fn ty_some(&self) -> Cow<'_, V::Type> {
        match self {
            ValueOfOption::Some(val) => Cow::Owned(val.ty()),
            ValueOfOption::None { ty_some } => Cow::Borrowed(ty_some),
        }
    }

    fn to_code<'a, T: IntoTokens>(
        &'a self,
        ctx: &mut ProgramContext,
        map_val: impl FnOnce(&'a V, &mut ProgramContext) -> T,
    ) -> TokenStream {
        match self {
            ValueOfOption::Some(val) => {
                let val = map_val(val, ctx);
                quote!( Some(#val) ).into_token_stream2()
            }
            ValueOfOption::None { ty_some } => {
                let ty_some = ty_some.type_to_program(ctx);
                quote!( None::<#ty_some> ).into_token_stream2()
            }
        }
    }
}

impl<V: Value> Value for ValueOfOption<V> {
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

    fn value_to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.to_code(ctx, V::value_to_serde)
    }

    fn value_to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, V> + IntoTokens {
        self.to_code(ctx, V::value_to_program)
    }
}

impl<V: ValueNotFromInput> ValueNotFromInput for ValueOfOption<V> {
    fn is_unreachable(&self) -> bool {
        match self {
            ValueOfOption::Some(v) => v.is_unreachable(),
            ValueOfOption::None { ty_some: _ } => false,
        }
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        match self {
            ValueOfOption::Some(val) => {
                let val = val.value_not_from_input_to_into_tokens();
                quote!( Some(#val) ).into_token_stream2()
            }
            ValueOfOption::None { ty_some } => {
                let ty_some = ty_some.type_non_generic_to_into_tokens();
                quote!( None::<#ty_some> ).into_token_stream2()
            }
        }
    }
}
