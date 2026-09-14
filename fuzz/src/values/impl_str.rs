use arbitrary::Arbitrary;
use proc_macro2::Literal;
use typed_quote::{IntoTokens, quote};

use crate::{
    types::{Type, TypeNonGeneric, TypeNonGenericIntoTypeWithInto, TypeOfStr, TypeOfString},
    utils::impl_many,
    values::{Value, ValueNotFromInput},
};

use super::ValueOfStr;

impl std::ops::Deref for ValueOfStr {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl_many!({
    {
        {
            use TypeOfStr as TYPE;
            use ValueOfStr as S;
        }
        {
            use String as S;
            use TypeOfString as TYPE;
        }
    }

    impl Value for S {
        type Type = TYPE;

        fn ty(&self) -> Self::Type {
            TYPE
        }

        fn arbitrary_value_of_type(
            TYPE {}: &Self::Type,
            u: &mut arbitrary::Unstructured<'_>,
        ) -> arbitrary::Result<Self> {
            Self::arbitrary(u)
        }

        fn value_to_serde(
            &self,
            ctx: &mut crate::program::ProgramContext,
        ) -> impl use<'_> + IntoTokens {
            self.ref_value_to_program(ctx)
        }

        fn value_to_program(
            &self,
            _: &mut crate::program::ProgramContext,
        ) -> impl use<'_> + IntoTokens {
            self.value_not_from_input_to_into_tokens()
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

    impl Type for TYPE {
        crate::types::impl_type_for_non_generic! {}
    }

    impl TypeNonGenericIntoTypeWithInto for TYPE {}
});

impl ValueNotFromInput for ValueOfStr {
    fn is_unreachable(&self) -> bool {
        false
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        super::cannot_initiate("value of <str>")
    }

    fn ref_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        Literal::string(&self.0)
    }

    fn box_value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let ref_this = self.ref_value_not_from_input_to_into_tokens();
        quote!( Box::<str>::from(#ref_this) )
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

impl ValueNotFromInput for String {
    fn is_unreachable(&self) -> bool {
        false
    }
    fn value_not_from_input_to_into_tokens(&self) -> impl IntoTokens {
        let s = Literal::string(self);
        quote!(String::from(#s))
    }
}

impl TypeNonGeneric for TypeOfStr {
    type ValueNotFromInput = ValueOfStr;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        quote!(str)
    }
}

impl TypeNonGeneric for TypeOfString {
    type ValueNotFromInput = String;
    fn type_non_generic_to_into_tokens(&self) -> impl IntoTokens {
        quote!(String)
    }
}
