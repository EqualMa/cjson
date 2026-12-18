use mutatis::{Generate, Mutate};
use proc_macro2::{Ident, Span, TokenStream};
use typed_quote::{Either, IntoTokens, quote, tokens::IterTokens};

use crate::{
    default_mutator::Limit,
    macros::{
        AnythingInProgram, ErasedAnythingInProgram, JsonWriteSource, ToProgram,
        ValueOfErasedAnythingInProgram,
    },
    program::{NameLowercase, ProgramContextFinished, ProgramContextOwned, SampleInputs},
};

#[derive(Debug)]
pub struct Sample<'a>(SampleInner<'a>);

// type SampleInner<'a> = SampleErasedInner<'a>;

#[derive(Debug)]
struct SampleInner<'a> {
    code: TokenStream,
    _phantom: std::marker::PhantomData<&'a ()>,
}

impl<'a> SampleInner<'a> {
    fn code_to_string(&self) -> String {
        self.code.to_string()
    }
}

impl<'a> Sample<'a> {
    pub fn code_to_string(&self) -> String {
        self.0.code_to_string()
    }
}

struct SampleTyped<T: ?Sized> {
    ctx: ProgramContextFinished,
    /// At least one.
    groups_of_sample_inputs: Vec<SampleInputs>,
    json_in_program: T,
}

impl<T> SampleTyped<T> {
    fn map_json_in_program<R>(self, f: impl FnOnce(T) -> R) -> SampleTyped<R> {
        let Self {
            ctx,
            groups_of_sample_inputs,
            json_in_program,
        } = self;
        SampleTyped {
            ctx,
            groups_of_sample_inputs,
            json_in_program: f(json_in_program),
        }
    }
}

impl<T: ?Sized> std::fmt::Debug for SampleTyped<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SampleTyped")
            .field("ctx", &self.ctx)
            .field("groups_of_sample_inputs", &self.groups_of_sample_inputs)
            .field("json_in_program", &"..")
            .finish()
    }
}

type SampleErasedInner<'a> =
    SampleTyped<Box<ValueOfErasedAnythingInProgram<dyn 'a + ErasedAnythingInProgram>>>;

pub struct SampleMutator<'a> {
    pub name: &'a NameLowercase,
    pub json_write_source: &'a JsonWriteSource,
    pub limit: usize,
}

impl<'a> Mutate<Sample<'a>> for SampleMutator<'a> {
    fn mutate(
        &mut self,
        mutations: &mut mutatis::Candidates<'_>,
        value: &mut Sample<'a>,
    ) -> mutatis::Result<()> {
        _ = (mutations, value);
        // TODO: do something
        Ok(())
    }
    fn mutation_count(&self, value: &Sample<'a>, shrink: bool) -> Option<u32> {
        _ = (value, shrink);
        Some(0)
    }
}

impl<'a> Generate<Sample<'a>> for SampleMutator<'a> {
    fn generate(&mut self, cx: &mut mutatis::Context) -> mutatis::Result<Sample<'a>> {
        let mut init = SampleTypedNewInit::default();
        let sample = SampleTyped::new(
            self.name.clone(),
            self.json_write_source,
            Limit::new(self.limit),
            cx,
            &mut init,
        )?;

        Ok(Sample(SampleInner {
            code: sample.to_code(),
            _phantom: std::marker::PhantomData,
        }))
    }
}

#[derive(Default)]
struct SampleTypedNewInit<'b> {
    ty: Init<<JsonWriteSource as ToProgram>::Type>,
    ty_to_program: Init<<JsonWriteSource as ToProgram>::TypeToProgram<'b>>,
}

struct Init<T>(Option<T>);

impl<T> Default for Init<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Init<T> {
    fn insert(&mut self, v: T) -> &mut T {
        assert!(self.0.is_none());
        self.0.insert(v)
    }
}

impl SampleTyped<()> {
    fn new<'a: 'b, 'b>(
        name: NameLowercase,
        json: &'a JsonWriteSource,
        limit: Limit,
        cx: &mut mutatis::Context,
        init: &'a mut SampleTypedNewInit<'b>,
    ) -> mutatis::Result<SampleTyped<impl use<'a> + AnythingInProgram>> {
        let mut ctx = ProgramContextOwned::new(name);

        let ty = json.get_type();
        let ty = init.ty.insert(ty);

        let ty = <JsonWriteSource as ToProgram>::type_to_program(ty, ctx.as_mut());
        let ty = init.ty_to_program.insert(ty);

        let json_in_program = json.to_program(ty, ctx.as_mut());

        let ctx = ctx.finish();

        let mut i = 0;
        let mut gen_sample_inputs = |cx: &mut _| {
            i += 1;
            if cfg!(trace_fuzz_mutate) {
                eprintln!("generating {i} sample inputs");
            }

            let ref mut limit = limit.clone();
            ctx.sample_inputs(limit, cx, |g| json_in_program.generate_sample_inputs(g))
        };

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

        Ok(SampleTyped {
            json_in_program,
            ctx,
            groups_of_sample_inputs,
        })
    }
}

impl<T: AnythingInProgram> SampleTyped<T> {
    fn erase<'a>(
        self,
    ) -> SampleTyped<Box<ValueOfErasedAnythingInProgram<dyn 'a + ErasedAnythingInProgram>>>
    where
        T: 'a,
    {
        let Self {
            ctx,
            groups_of_sample_inputs,
            json_in_program,
        } = self;
        SampleTyped {
            ctx,
            groups_of_sample_inputs,
            json_in_program: json_in_program.box_erased(),
        }
    }

    fn code_to_string(&self) -> String {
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
            #![recursion_limit = "1024"]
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
