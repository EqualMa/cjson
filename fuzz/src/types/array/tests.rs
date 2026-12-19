use mutatis::Session;
use typed_quote::{IntoTokens, quote};

use crate::{
    default_mutator::Limit,
    generic_type::GenericType,
    program::{NameLowercase, ProgramContextOwned},
    traits::{IntoJsonKeyColonValue, Trait},
    types::{Type, TypeInProgram},
    utils::mutate::session_just_generate,
    value_from_input::ValueFromInputOfTrait,
    values::{Value, ValueInProgram, ValueSized},
};

use super::ValueOfArrayTopLevelNotFromInput;

type TyItem = <IntoJsonKeyColonValue as Trait>::Types;
type ValItem = <<IntoJsonKeyColonValue as Trait>::Types as Type>::ValueMaybeFromInput;

const LIMIT: usize = 1024;

#[test]
fn array_of_generic_type() {
    let generic_type = GenericType::new();
    let ty_item = TyItem::__Generic(generic_type.clone());
    let val_item = ValItem::__FromInput(ValueFromInputOfTrait::new(generic_type));
    let val = ValueOfArrayTopLevelNotFromInput {
        ty_item,
        values: vec![val_item; 2],
    };

    let ty = val.ty();

    let mut ctx = ProgramContextOwned::new(NameLowercase::test0());

    let ty_to_program = ty.type_to_program(ctx.as_mut());
    let val_to_program = val.value_sized_to_program(&ty_to_program, ctx.as_mut());

    let ctx = ctx.finish();
    let fn_sig = ctx.to_fn_sig().into_token_stream2();

    let expected = quote!(
        <Ttest0I0 : ::cjson::ser::IntoJsonKeyColonValue + ::serde_core::Serialize,>
        (arg_test0_0: Ttest0I0, arg_test0_1: Ttest0I0,)
    );

    assert_eq!(
        fn_sig.to_string(),
        expected.into_token_stream2().to_string()
    );

    let mut session = Session::new().seed(0);

    let sample_inputs = session_just_generate(&mut session, |cx| {
        ctx.sample_inputs(&mut Limit::new(LIMIT), cx, |mut g| {
            let ty = ty_to_program.generate_sample_inputs(g.as_mut())?;
            let ty = ty.into_owned();
            val_to_program.generate_sample_inputs(&ty, g)
        })
    })
    .unwrap();

    // eprintln!()
}
