use std::any::Any;

use arbitrary::Arbitrary;
use mutatis::{DefaultMutate, Generate};
use proc_macro2::{Ident, Span, TokenStream};
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    default_mutator::{DefaultMutateWithLimit, GenerateWithLimit, Limit},
    generic_type::DefineBounds,
    types::{TypeInProgram, TypeNonGeneric, TypeNonGenericSized},
    utils::impl_many,
    values::{ValueInProgramSized, ValueNotFromInputSized},
};

#[derive(Debug)]
pub(crate) struct ProgramContext<'a, 'b> {
    prefix_lowercase: &'a NameLowercase,
    generic_types: &'b mut Vec<GenericType>,
    args: &'b mut Vec<Arg>,
}

#[derive(Debug)]
pub(crate) struct ProgramContextOwned {
    prefix_lowercase: NameLowercase,
    generic_types: Vec<GenericType>,
    args: Vec<Arg>,
}

impl ProgramContextOwned {
    pub(crate) fn new(prefix_lowercase: NameLowercase) -> Self {
        Self {
            prefix_lowercase,
            generic_types: Default::default(),
            args: Default::default(),
        }
    }

    pub(crate) fn as_mut(&mut self) -> ProgramContext<'_, '_> {
        ProgramContext {
            prefix_lowercase: &self.prefix_lowercase,
            generic_types: &mut self.generic_types,
            args: &mut self.args,
        }
    }

    pub(crate) fn finish(self) -> ProgramContextFinished {
        ProgramContextFinished(self)
    }
}

#[derive(Debug, Clone, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub struct NameLowercase(String);

impl NameLowercase {
    pub fn test0() -> Self {
        Self("test0".into())
    }

    pub fn my0testcase4json() -> Self {
        Self("my0testcase4json".into())
    }
}

impl NameLowercase {
    const DEFAULT_BYTES_LEN: usize = 8;

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Arbitrary<'_> for NameLowercase {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        let v = u.bytes(Self::DEFAULT_BYTES_LEN)?;
        let this = {
            let mut prefix = data_encoding::BASE32_NOPAD.encode(v);
            prefix.make_ascii_lowercase();
            prefix
        };
        Ok(Self(this))
    }
    fn size_hint(_depth: usize) -> (usize, Option<usize>) {
        (Self::DEFAULT_BYTES_LEN, Some(Self::DEFAULT_BYTES_LEN))
    }
}

impl<'a, 'b> ProgramContext<'a, 'b> {
    // pub(crate) fn new_with_prefix_lowercase(prefix_lowercase: NameLowercase) -> Self
    // where
    //     D: Default,
    // {
    //     Self {
    //         prefix_lowercase,
    //         generic_types: Vec::new(),
    //         args: Vec::new(),
    //     }
    // }

    pub(crate) fn as_mut(&mut self) -> ProgramContext<'a, '_> {
        ProgramContext {
            prefix_lowercase: self.prefix_lowercase,
            generic_types: self.generic_types,
            args: self.args,
        }
    }
}

pub(crate) struct GeneratingSampleInputs<'a> {
    limit: &'a mut Limit,
    cx: &'a mut mutatis::Context,
    generic_types_made_concrete: &'a mut [Option<GenericTypeMadeConcrete>],
    args_made_concrete: &'a mut [Option<ArgumentMadeConcrete>],
    args_contain_unreachable_input: &'a mut bool,
}

impl<'a> GeneratingSampleInputs<'a> {
    pub(crate) fn as_mut(&mut self) -> GeneratingSampleInputs<'_> {
        GeneratingSampleInputs {
            cx: self.cx,
            limit: self.limit,
            generic_types_made_concrete: self.generic_types_made_concrete,
            args_made_concrete: self.args_made_concrete,
            args_contain_unreachable_input: self.args_contain_unreachable_input,
        }
    }
    pub(crate) fn generate<T: DefaultMutateWithLimit>(&mut self) -> ::mutatis::Result<T> {
        T::DefaultMutateWithLimit::default().generate_with_limit(self.limit, self.cx)
    }

    pub(crate) fn generate_sample_generic_type<T: TypeNonGeneric>(
        self,
        DefinedGenericTypeIndex { index }: DefinedGenericTypeIndex,
        ty: T,
    ) -> &'a T {
        let tp = &mut self.generic_types_made_concrete[index];
        assert!(
            tp.is_none(),
            "generic type at {index} was already generated"
        );

        let ts = ty
            .type_non_generic_to_program()
            .to_ty()
            .into_token_stream2();

        let ty_concrete = Box::<T>::new(ty) as Box<dyn Any>;

        let c = tp.insert(GenericTypeMadeConcrete { ty_concrete, ts });

        let ty_concrete = c.ty_concrete.downcast_ref::<T>().unwrap();

        ty_concrete
    }

    pub(crate) fn generate_sample_argument<TY: TypeNonGenericSized>(
        self,
        index: DefinedArgumentIndex,
        ty: &TY,
    ) -> ::mutatis::Result<()> {
        self.generate_sample_argument_impl::<TY::ValueNotFromInputSized>(index, ty)
    }

    pub(crate) fn generate_sample_argument_impl<V: ValueNotFromInputSized>(
        self,
        DefinedArgumentIndex { index }: DefinedArgumentIndex,
        ty: &V::TypeNonGenericSized,
    ) -> ::mutatis::Result<()> {
        let arg = &mut self.args_made_concrete[index];
        assert!(arg.is_none(), "argument at {index} was already generated");

        let val = V::generate_value_of_type(ty, self.limit, self.cx)?;

        if val.is_unreachable() {
            *self.args_contain_unreachable_input = true;
        }
        let ts = val
            .value_not_from_input_sized_to_program()
            .to_expr()
            .into_token_stream2();
        let val_concrete = Box::new(val);

        let _c = arg.insert(ArgumentMadeConcrete { val_concrete, ts });

        Ok(())
    }
}

#[derive(Debug)]
struct GenericTypeMadeConcrete {
    ty_concrete: Box<dyn Any>,
    ts: TokenStream,
}

#[derive(Debug)]
struct ArgumentMadeConcrete {
    val_concrete: Box<dyn Any>,
    ts: TokenStream,
}

#[derive(Debug)]
pub(crate) struct Program {
    generic_types: Vec<GenericType>,
    args: Vec<Arg>,
    program: TokenStream,
}

#[derive(Debug)]
pub(crate) struct DefinedGenericType {
    /// index of the generic type in program context
    index: usize,
    name: Ident,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DefinedGenericTypeIndex {
    index: usize,
}

#[derive(Debug)]
pub(crate) struct DefinedArgument {
    index: usize,
    name: Ident,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DefinedArgumentIndex {
    index: usize,
}

impl_many!({
    {
        {
            use DefinedGenericType as DEFINED;
            use DefinedGenericTypeIndex as INDEX;
        }
        {
            use DefinedArgument as DEFINED;
            use DefinedArgumentIndex as INDEX;
        }
    }

    impl DEFINED {
        pub(crate) fn name(&self) -> &Ident {
            &self.name
        }

        pub(crate) fn index(&self) -> INDEX {
            INDEX { index: self.index }
        }
    }
});

impl ProgramContext<'_, '_> {
    pub(crate) fn define_generic_type<B: DefineBounds>(&mut self) -> DefinedGenericType {
        if cfg!(cjson_fuzz_trace_define_generic_type) {
            eprintln!(
                "define_generic_type {}: {}",
                std::any::type_name::<B>(),
                std::backtrace::Backtrace::force_capture()
            );
        }

        let bounds = B::define_bounds(self.as_mut()).into_token_stream2();
        let index = self.generic_types.len();
        let name = format!("T{}I{index}", self.prefix_lowercase.0);
        let name = Ident::new(&name, Span::call_site());
        self.generic_types.push(GenericType {
            name: name.clone(),
            bounds,
        });
        DefinedGenericType { index, name }
    }

    pub(crate) fn define_arg(&mut self, ty: TokenStream) -> DefinedArgument {
        let index = self.args.len();
        let name = format!("arg_{}_{index}", self.prefix_lowercase.0);
        let name = Ident::new(&name, Span::call_site());
        self.args.push(Arg {
            name: name.clone(),
            ty,
        });
        DefinedArgument { index, name }
    }

    pub(crate) fn prefix_lowercase(&self) -> &NameLowercase {
        &self.prefix_lowercase
    }
}

#[derive(Debug)]
pub(crate) struct ProgramContextFinished(ProgramContextOwned);

impl ProgramContextFinished {
    pub(crate) fn prefix_lowercase(&self) -> &NameLowercase {
        &self.0.prefix_lowercase
    }

    pub(crate) fn to_fn_sig(&self) -> impl IntoTokens {
        let generic_types = IterTokens(
            self.0
                .generic_types
                .iter()
                .map(|GenericType { name, bounds }| quote!( #name: #bounds , )),
        );
        let args = IterTokens(
            self.0
                .args
                .iter()
                .map(|Arg { name, ty }| quote!( #name : #ty , )),
        );
        quote!( <#generic_types> (#args) )
    }

    pub(crate) fn sample_inputs(
        &self,
        limit: &mut Limit,
        cx: &mut mutatis::Context,
        f: impl FnOnce(GeneratingSampleInputs<'_>) -> mutatis::Result<()>,
    ) -> mutatis::Result<SampleInputs> {
        let mut generic_types_made_concrete = (0..self.0.generic_types.len())
            .map(|_| None)
            .collect::<Vec<_>>();
        let mut args_made_concrete = (0..self.0.args.len()).map(|_| None).collect::<Vec<_>>();
        let mut args_contain_unreachable_input = false;
        () = f(GeneratingSampleInputs {
            limit,
            cx,
            generic_types_made_concrete: &mut generic_types_made_concrete,
            args_made_concrete: &mut args_made_concrete,
            args_contain_unreachable_input: &mut args_contain_unreachable_input,
        })?;

        Ok(SampleInputs {
            generics: generic_types_made_concrete
                .into_iter()
                .map(|v| v.expect("generic type should be made concrete").ts)
                .collect(),
            args: args_made_concrete
                .into_iter()
                .map(|v| v.expect("argument should be made concrete").ts)
                .collect(),
            args_contain_unreachable_input,
        })
    }

    pub(crate) fn no_inputs(&self) -> bool {
        self.0.generic_types.is_empty() && self.0.args.is_empty()
    }
}

#[derive(Debug)]
pub(crate) struct SampleInputs {
    pub generics: Vec<TokenStream>,
    pub args: Vec<TokenStream>,
    pub args_contain_unreachable_input: bool,
}

#[derive(Debug)]
struct GenericType {
    name: Ident,
    bounds: TokenStream,
}

type SampleTy = fn(&mut arbitrary::Unstructured<'_>) -> arbitrary::Result<GenericTypeMadeConcrete>;

#[derive(Debug)]
pub(crate) struct SampledValue {
    pub value: TokenStream,
    pub contains_unreachable_value: bool,
}

#[derive(Debug)]
struct Arg {
    name: Ident,
    ty: TokenStream,
}
