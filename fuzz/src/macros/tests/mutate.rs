use mutatis::Session;
use typed_quote::IntoTokens;

use crate::{
    default_mutator::ValueWithConstLimit,
    macros::{AnythingInProgram as _, MacroJson, ToProgram},
    program::{NameLowercase, ProgramContextOwned},
};

const LIMIT: usize = 2usize.pow(5);

#[test]
fn mutate_macro_json() {
    // <MacroJson as DefaultM>::Def
    let mut session = Session::new().seed(0).shrink(false);

    let mut value: ValueWithConstLimit<MacroJson, LIMIT> = session.generate().unwrap();

    () = session.mutate(&mut value).unwrap();

    let mut ctx = ProgramContextOwned::new(NameLowercase::test0());
    let value = value.to_program(ctx.as_mut());

    let ts = value.to_tokens().into_token_stream2();
    eprintln!("{ts}")
}
