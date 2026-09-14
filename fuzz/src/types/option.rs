use typed_quote::{IntoTokens, quote};

use crate::{
    types::{Type, TypeNonGeneric, TypeNonGenericIntoType},
    values::{ValueOfOption, ValueTopLevelMaybeFromInput},
};

use super::TypeOfOption;

// impl<T: Type> Type for TypeOfOption<T> {
//     type NonGeneric = TypeOfOption<T::NonGeneric>;
//     type ValueMaybeFromInput = ValueTopLevelMaybeFromInput<ValueOfOption<T::ValueMaybeFromInput>>;
// }

// impl<T: TypeNonGeneric> TypeNonGeneric for TypeOfOption<T> {
//     type ValueNotFromInput = ValueOfOption<T::ValueNotFromInput>;

//     fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
//         let ty_some = self.0.type_non_generic_to_into_tokens();
//         quote!(Option<#ty_some>)
//     }
// }

// impl<T: TypeNonGenericIntoType<T>> TypeNonGeneric for TypeOfOption<T> {
// }
