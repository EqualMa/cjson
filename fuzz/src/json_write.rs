use arbitrary::Arbitrary;
use mutatis::{DefaultMutate, Mutate};
use proc_macro2::{Ident, Span, TokenStream};
use typed_quote::{Either, IntoTokens, quote, tokens::IterTokens};

use crate::{
    macros::{JsonWriteSource, ToProgram},
    program::{NameLowercase, ProgramContext, SampleInputs},
};

pub struct Sample {
    sample_program: SampleProgram,
    ctx: FinalizedProgramContext,
    /// At least one.
    groups_of_sample_inputs: Vec<SampleInputs>,
}

impl DefaultMutate for Sample {
    type DefaultMutate = SampleDefaultMutate;
}

#[derive(Debug, Default)]
pub struct SampleDefaultMutate;

impl Mutate<Sample> for SampleDefaultMutate {
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut Sample,
    ) -> mutatis::Result<()> {
        todo!()
    }
}

struct FinalizedProgramContext {
    ctx: ProgramContext,
    json_write_source: TokenStream,
    json_serde: TokenStream,
}

#[derive(Debug, Arbitrary)]
pub(crate) struct SampleProgram {
    pub name_lowercase: NameLowercase,
    pub json_write_source: JsonWriteSource,
}

impl std::fmt::Debug for Sample {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sample")
            .field("sample_program", &self.sample_program)
            .finish()
    }
}

impl Sample {
    pub fn code_to_string(&self) -> String {
        self.to_code().to_string()
    }

    pub(crate) fn new(
        sample_program: SampleProgram,
        gen_sample_inputs: impl FnOnce(&ProgramContext) -> Vec<SampleInputs>,
    ) -> Self {
        let mut ctx =
            ProgramContext::new_with_prefix_lowercase(sample_program.name_lowercase.clone());

        let json = &sample_program.json_write_source;

        let json_write_source = json.to_program(&mut ctx).into_token_stream2();
        let json_serde = json.to_serde_json_value(&mut ctx).into_token_stream2();

        let groups_of_sample_inputs = gen_sample_inputs(&ctx);

        Self {
            sample_program,
            ctx: FinalizedProgramContext {
                ctx,
                json_write_source,
                json_serde,
            },
            groups_of_sample_inputs,
        }
    }

    fn to_code(&self) -> TokenStream {
        let name_lowercase = self.sample_program.name_lowercase.as_str();
        let ref fn_name = Ident::new(&format!("json_{name_lowercase}"), Span::call_site());

        let ctx = &self.ctx.ctx;
        let fn_sig = ctx.to_fn_sig();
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

        let json_serde = &self.ctx.json_serde;
        let json_write_source = &self.ctx.json_write_source;

        let ts = quote!(
            fn #fn_name #fn_sig {
                let json_from_serde = #json_serde;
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

impl Arbitrary<'_> for Sample {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        let sample_program = SampleProgram::arbitrary(u)?;

        let mut err = None;
        let this = Self::new(sample_program, |ctx| {
            let test_count: usize = if ctx.no_inputs() {
                1
            } else {
                let extra = u8::arbitrary(u).unwrap_or_default();
                3 + (extra as usize)
            };

            let mut res = Vec::with_capacity(test_count);

            for _i in 0..test_count {
                match ctx.sample_inputs(u) {
                    Ok(v) => res.push(v),
                    Err(e) => {
                        match e {
                            arbitrary::Error::NotEnoughData => {}
                            _ => err = Some(e),
                        }
                        break;
                    }
                }
            }

            res
        });

        if let Some(err) = err {
            return Err(err);
        }

        Ok(this)
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        (SampleProgram::size_hint(depth).0, None)
    }
}
