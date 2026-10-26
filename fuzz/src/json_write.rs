use proc_macro2::{Ident, Span, TokenStream};
use typed_quote::{Either, IntoTokens, quote, tokens::IterTokens};

use crate::{
    macros::{AnythingInProgram, JsonWriteSource, ToProgram},
    program::{NameLowercase, ProgramContextFinished, ProgramContextOwned, SampleInputs},
};

pub struct Sample<T> {
    json_in_program: T,
    ctx: ProgramContextFinished,
    /// At least one.
    groups_of_sample_inputs: Vec<SampleInputs>,
}

impl Sample<()> {
    pub(crate) fn new<'a>(
        name: NameLowercase,
        json: &'a JsonWriteSource,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Sample<impl use<'a> + AnythingInProgram>> {
        let mut ctx = ProgramContextOwned::new(name);

        let json_in_program = json.to_program(ctx.as_mut());

        let ctx = ctx.finish();

        let gen_sample_inputs =
            |cx: &mut _| ctx.sample_inputs(cx, |g| json_in_program.generate_sample_inputs(g));

        let groups_of_sample_inputs = if ctx.no_inputs() {
            vec![gen_sample_inputs(cx)?]
        } else {
            // TODO: mutate initial sample_inputs with types and values mutated or just values mutated instead of generating new sample_inputs

            // at least 10 tests
            let len = 10 + cx.rng().gen_index(11).unwrap();

            (0..len)
                .map(|_| gen_sample_inputs(cx))
                .collect::<Result<Vec<_>, _>>()?
        };

        Ok(Sample {
            json_in_program,
            ctx,
            groups_of_sample_inputs,
        })
    }
}

impl<T: AnythingInProgram> Sample<T> {
    pub fn code_to_string(&self) -> String {
        self.to_code().to_string()
    }

    fn to_code(&self) -> TokenStream {
        let name_lowercase = self.ctx.prefix_lowercase().as_str();
        let ref fn_name = Ident::new(&format!("json_{name_lowercase}"), Span::call_site());

        let fn_sig = self.ctx.to_fn_sig();
        let tests = IterTokens(self.groups_of_sample_inputs.iter().map(|sample_inputs| {
            let &SampleInputs {
                ref generics,
                ref args,
                args_contain_unreachable_input,
            } = sample_inputs;

            let generics = IterTokens(generics.into_iter().map(|ts| quote!(#ts ,)));
            let args = IterTokens(args.into_iter().map(|ts| quote!(#ts ,)));

            let inner = quote!( #fn_name::<#generics>(#args) );

            let ts = if args_contain_unreachable_input {
                Either::A(quote!( let _ = || -> () { #inner }; ))
            } else {
                Either::B(quote!( #inner; ))
            };
            ts
        }));

        let test_name = Ident::new(&format!("test_{name_lowercase}"), Span::call_site());

        let serde_json_value = self.json_in_program.to_serde_json_value();
        let json_write_source = self.json_in_program.to_tokens();

        let ts = quote!(
            fn #fn_name #fn_sig {
                let json_from_serde = #serde_json_value;
                let json_from_cjson = ::cjson::json_to_string!(#json_write_source);
                assert_eq!(
                    ::serde_json::from_str::<::serde_json::Value>(&json_from_cjson).unwrap(),
                    json_from_serde,
                );
            }
            #[test]
            fn #test_name() {
                #tests
            }
        );

        ts.into_token_stream2()
    }
}
