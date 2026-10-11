use arbitrary::Arbitrary;
use proc_macro2::{Ident, Span, TokenStream};
use typed_quote::{Either, IntoTokens, quote, tokens::IterTokens};

use crate::{
    macros::{JsonWriteSource, ToProgram},
    program::{ProgramContext, SampleInputs},
};

pub struct Sample {
    code: TokenStream,
    json_write_source: JsonWriteSource,
    program_context: ProgramContext,
}

impl std::fmt::Debug for Sample {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sample")
            .field("code", &self.code.to_string())
            .field("json_write_source", &self.json_write_source)
            .field("program_context", &self.program_context)
            .finish()
    }
}

impl Sample {
    pub fn code_to_string(&self) -> String {
        self.code.to_string()
    }
}

impl Arbitrary<'_> for Sample {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        let json = JsonWriteSource::arbitrary(u)?;

        let mut ctx_owned = ProgramContext::arbitrary(u)?;
        let ref mut ctx = ctx_owned;

        let json_write_source = json.to_program(ctx);
        let json_from_serde = json.to_serde_json_value(ctx);
        let ref fn_name = Ident::new(
            &format!("json_{}", ctx.prefix_lowercase()),
            Span::call_site(),
        );
        let fn_sig = ctx.to_fn_sig();

        let test_count = if ctx.no_inputs() {
            1
        } else {
            3 + u.arbitrary_iter::<()>()?.count()
        };

        let tests = IterTokens(
            (0..test_count)
                .map(|_i| {
                    let SampleInputs {
                        generics,
                        args,
                        args_contain_unreachable_input,
                    } = ctx.sample_inputs(u)?;

                    let generics = IterTokens(generics.into_iter().map(|ts| quote!(#ts ,)));
                    let args = IterTokens(args.into_iter().map(|ts| quote!(#ts ,)));

                    let inner = quote!( #fn_name::<#generics>(#args) );

                    let ts = if args_contain_unreachable_input {
                        Either::A(quote!( let _ = || -> () { #inner }; ))
                    } else {
                        Either::B(quote!( #inner; ))
                    };
                    Ok(ts)
                })
                .collect::<arbitrary::Result<Vec<_>>>()?,
        );

        let test_name = Ident::new(
            &format!("test_{}", ctx.prefix_lowercase()),
            Span::call_site(),
        );

        let ts = quote!(
            fn #fn_name #fn_sig {
                let json_from_serde = #json_from_serde;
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

        Ok(Self {
            code: ts.into_token_stream2(),
            json_write_source: json,
            program_context: ctx_owned,
        })
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        (crate::macros::JsonWriteSource::size_hint(depth).0, None)
    }
}
