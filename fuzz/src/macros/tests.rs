use typed_quote::{IntoTokens, quote};

use crate::{
    generic_type::GenericType,
    program::{NameLowercase, ProgramContextOwned},
    traits::{self, IntoJson, Trait},
    types::{Type, TypeOfOption},
    value_from_input::ValueFromInput,
    values::{Value, ValueSized},
};

use super::MacroJsonRuntimeValue;

mod mutate;

type ImplTrait<T> = <T as Trait>::Types;

type ValueOfIntoJson = <<traits::IntoJson as Trait>::Types as Type>::ValueMaybeFromInput;

type ValueOfOption = <TypeOfOption<ImplTrait<IntoJson>> as Type>::ValueMaybeFromInput;

type TypesOfIntoJson = ImplTrait<IntoJson>;

#[test]
fn test() {
    let json = MacroJsonRuntimeValue {
        value: ValueOfIntoJson::Option(Box::new(ValueOfOption::TopLevelFromInput(
            ValueFromInput::new(TypeOfOption(TypesOfIntoJson::__Generic(GenericType::new()))),
        )))
        .into(),
        gen_as_type: true,
    };

    let mut ctx = ProgramContextOwned::new(NameLowercase::test0());

    let ty = json.value.ty();

    let ty_in_program = ty.type_to_program(ctx.as_mut());

    let _json_in_program = json
        .value
        .value_sized_to_program(&ty_in_program, ctx.as_mut());

    let expected = quote!(
        <Ttest0I0: ::cjson::ser::IntoJson + ::serde_core::Serialize,>(
            arg_test0_0: Option<Ttest0I0>,
        )
    )
    .into_token_stream2();

    // assert_eq!(ts.to_string(), expected.to_string());

    let fn_sig = ctx.finish().to_fn_sig().into_token_stream2();
    assert_eq!(fn_sig.to_string(), expected.to_string());
}
