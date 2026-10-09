use arbitrary::Arbitrary;
use proc_macro2::Literal;
use typed_quote::{IntoTokens, quote};

use crate::{
    types::{
        Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeNonGenericSized, TypeOfStr,
        TypeOfString, TypeSized,
    },
    values::{Value, ValueNotFromInput, ValueNotFromInputSized, ValueSized},
};

use super::ValueOfStr;

// impl std::ops::Deref for ValueOfStr {
//     type Target = String;

//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }

impl Value for ValueOfStr {
    type Type = TypeOfStr;

    fn ty(&self) -> Self::Type {
        TypeOfStr
    }

    fn arbitrary_value_of_type(
        TypeOfStr {}: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        u.arbitrary()
    }

    fn value_to_serde(&self, _: &mut crate::program::ProgramContext) -> impl use<'_> + IntoTokens {
        self.ref_value_not_from_input_to_into_tokens()
    }

    fn ref_value_to_program(
        &self,
        _: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.ref_value_not_from_input_to_into_tokens()
    }

    fn box_value_to_program(
        &self,
        _: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.box_value_not_from_input_to_into_tokens()
    }

    fn rc_value_to_program(
        &self,
        _: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.rc_value_not_from_input_to_into_tokens()
    }

    fn arc_value_to_program(
        &self,
        _: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.arc_value_not_from_input_to_into_tokens()
    }
}

impl ValueNotFromInput for ValueOfStr {
    type TypeNonGeneric = TypeOfStr;

    fn is_unreachable(&self) -> bool {
        false
    }

    fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        Literal::string(&self.0)
    }

    fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let ref_this = self.ref_value_not_from_input_to_into_tokens();
        quote!(::std::rc::Rc::<str>::from(#ref_this))
    }

    fn rc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let ref_this = self.ref_value_not_from_input_to_into_tokens();
        quote!(::std::rc::Rc::<str>::from(#ref_this))
    }

    fn arc_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let ref_this = self.ref_value_not_from_input_to_into_tokens();
        quote!(::std::sync::Arc::<str>::from(#ref_this))
    }
}

impl Type for TypeOfStr {
    crate::types::impl_type_for_non_generic! {}

    type TopLevelInputType = crate::types::TypeOfRef<TypeOfStr>;
    fn type_from_top_level_input(
        crate::types::TypeOfRef(self::TypeOfStr): &Self::TopLevelInputType,
    ) -> Self {
        TypeOfStr
    }
    fn type_into_top_level_input(&self) -> Self::TopLevelInputType {
        let Self = self;
        crate::types::TypeOfRef(TypeOfStr)
    }
}

impl TypeNonGenericIntoTypeWithInto for TypeOfStr {}

impl TypeNonGeneric for TypeOfStr {
    type ValueNotFromInput = ValueOfStr;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        quote!(str)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl Value for String {
    type Type = TypeOfString;

    fn ty(&self) -> Self::Type {
        TypeOfString
    }

    fn arbitrary_value_of_type(
        TypeOfString {}: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        Self::arbitrary(u)
    }

    fn value_to_serde(&self, _: &mut crate::program::ProgramContext) -> impl use<'_> + IntoTokens {
        Literal::string(self)
    }

    impl_pointer_value_to_program! {'_}
}

impl ValueSized for String {
    type TypeSized = TypeOfString;
    fn value_to_program(
        &self,
        _: &mut crate::program::ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.value_not_from_input_to_into_tokens()
    }
}

impl ValueNotFromInput for String {
    type TypeNonGeneric = TypeOfString;
    fn is_unreachable(&self) -> bool {
        false
    }

    impl_pointer_value_not_from_input_to_into_tokens! {}
}

impl ValueNotFromInputSized for String {
    type TypeNonGenericSized = TypeOfString;
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let s = Literal::string(self);
        quote!(String::from(#s))
    }
}

impl TypeNonGeneric for TypeOfString {
    type ValueNotFromInput = String;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        quote!(String)
    }
    type TopLevelInputTypeNonGeneric = Self::TopLevelInputType;
}

impl TypeNonGenericSized for TypeOfString {
    type ValueNotFromInputSized = String;
}

impl Type for TypeOfString {
    crate::types::impl_type_for_non_generic! {}
    crate::types::impl_type_for_sized! {}
}

impl TypeSized for TypeOfString {
    type ValueMaybeFromInputSized = Self::ValueMaybeFromInput;
    type NonGenericSized = Self::NonGeneric;
}

impl TypeNonGenericIntoTypeWithInto for TypeOfString {}
