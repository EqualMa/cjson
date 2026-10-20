use arbitrary::Arbitrary;
use proc_macro2::{Ident, Span, TokenStream};
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{generic_type::DefineBounds, types::TypeNonGeneric};

#[derive(Debug)]
pub(crate) struct ProgramContext {
    prefix_lowercase: NameLowercase,
    generic_types: Vec<GenericType>,
    args: Vec<Arg>,
}

#[derive(Debug, Clone, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct NameLowercase(String);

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
    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        (Self::DEFAULT_BYTES_LEN, Some(Self::DEFAULT_BYTES_LEN))
    }
}

impl Arbitrary<'_> for ProgramContext {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> {
        NameLowercase::arbitrary(u).map(Self::new_with_prefix_lowercase)
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        NameLowercase::size_hint(depth)
    }
}

impl ProgramContext {
    pub(crate) fn new_with_prefix_lowercase(prefix_lowercase: NameLowercase) -> Self {
        Self {
            prefix_lowercase,
            generic_types: Vec::new(),
            args: Vec::new(),
        }
    }
}

pub(crate) struct ConcreteTypes {
    generic_types_made_concrete: Vec<GenericTypeMadeConcrete>,
}
impl ConcreteTypes {
    pub(crate) fn get_concrete_type<TNG: TypeNonGeneric>(
        &self,
        ty_index: DefinedGenericTypeIndex,
    ) -> &TNG {
        let t = self
            .generic_types_made_concrete
            .get(ty_index.index)
            .expect("unknown generic type");
        let tng = t
            .ty_concrete
            .downcast_ref::<TNG>()
            .expect("generic type mismatched");
        tng
    }
}

#[derive(Debug)]
pub(crate) struct GenericTypeMadeConcrete {
    ty_concrete: Box<dyn std::any::Any>,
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

impl DefinedGenericType {
    pub(crate) fn name(&self) -> &Ident {
        &self.name
    }

    pub(crate) fn index(&self) -> DefinedGenericTypeIndex {
        DefinedGenericTypeIndex { index: self.index }
    }
}

impl ProgramContext {
    pub(crate) fn define_generic_type<B: DefineBounds>(&mut self) -> DefinedGenericType {
        let bounds = B::define_bounds(self).into_token_stream2();
        self.impl_define_generic_type(bounds, |u| {
            <<B::ConcreteTypes as crate::types::Type>::NonGeneric as Arbitrary>::arbitrary(u).map(
                |tng| GenericTypeMadeConcrete {
                    ts: <_ as TypeNonGeneric>::type_non_generic_to_into_tokens(&tng)
                        .into_token_stream2(),
                    ty_concrete: Box::new(tng) as _,
                },
            )
        })
    }
    fn impl_define_generic_type(
        &mut self,
        bounds: TokenStream,
        sample_ty: SampleTy,
    ) -> DefinedGenericType {
        let index = self.generic_types.len();
        let name = format!("T{}I{index}", self.prefix_lowercase.0);
        let name = Ident::new(&name, Span::call_site());
        self.generic_types.push(GenericType {
            name: name.clone(),
            bounds,
            sample_ty,
        });
        DefinedGenericType { index, name }
    }

    pub(crate) fn define_arg(&mut self, ty: TokenStream, sample: impl Into<SampleValue>) -> Ident {
        self.impl_define_arg(ty, sample.into())
    }
    pub(crate) fn define_arg_of_never_type(&mut self, ty: TokenStream) -> Ident {
        self.impl_define_arg(
            ty,
            SampleValue::Fn(|_, _| {
                Ok(SampledValue {
                    value: quote!(panic!() as _).into_token_stream2(),
                    contains_unreachable_value: true,
                })
            }),
        )
    }
    fn impl_define_arg(&mut self, ty: TokenStream, sample_value: SampleValue) -> Ident {
        let i = self.args.len();
        let name = format!("arg_{}_{i}", self.prefix_lowercase.0);
        let name = Ident::new(&name, Span::call_site());
        self.args.push(Arg {
            name: name.clone(),
            ty,
            sample_value,
        });
        name
    }

    pub(crate) fn prefix_lowercase(&self) -> &NameLowercase {
        &self.prefix_lowercase
    }

    pub(crate) fn to_fn_sig(&self) -> impl IntoTokens {
        let generic_types = IterTokens(self.generic_types.iter().map(
            |GenericType {
                 name,
                 bounds,
                 sample_ty: _,
             }| quote!( #name: #bounds , ),
        ));
        let args = IterTokens(self.args.iter().map(
            |Arg {
                 name,
                 ty,
                 sample_value: _,
             }| quote!( #name : #ty , ),
        ));
        quote!( <#generic_types> (#args) )
    }

    pub(crate) fn sample_inputs(
        &self,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<SampleInputs> {
        let generic_types_len = self.generic_types.len();
        let generic_types_made_concrete = (0..generic_types_len)
            .map(|i| (self.generic_types[i].sample_ty)(u))
            .collect::<arbitrary::Result<_>>()?;

        let generic_types_made_concrete = ConcreteTypes {
            generic_types_made_concrete,
        };

        let mut args_contain_unreachable_input = false;

        let args_len = self.args.len();
        let mut input_args_made_concrete: Vec<Option<TokenStream>> =
            (0..args_len).map(|_| None).collect();

        for i in 0..args_len {
            if input_args_made_concrete[i].is_none() {
                let sample_value = &self.args[i].sample_value;

                let SampledValue {
                    value,
                    contains_unreachable_value,
                } = sample_value.generate(&generic_types_made_concrete, u)?;

                if contains_unreachable_value {
                    args_contain_unreachable_input = true;
                }

                input_args_made_concrete[i] = Some(value);
            }
        }

        let generics = generic_types_made_concrete
            .generic_types_made_concrete
            .into_iter()
            .map(|t| t.ts)
            .collect();

        let args = input_args_made_concrete
            .into_iter()
            .map(|v| v.expect("argument should have been made concrete"))
            .collect();

        Ok(SampleInputs {
            generics,
            args,
            args_contain_unreachable_input,
        })
    }

    pub(crate) fn no_inputs(&self) -> bool {
        self.generic_types.is_empty() && self.args.is_empty()
    }
}

pub(crate) struct SampleInputs {
    pub generics: Vec<TokenStream>,
    pub args: Vec<TokenStream>,
    pub args_contain_unreachable_input: bool,
}

#[derive(Debug)]
struct GenericType {
    name: Ident,
    bounds: TokenStream,
    sample_ty: SampleTy,
}

type SampleTy = fn(&mut arbitrary::Unstructured<'_>) -> arbitrary::Result<GenericTypeMadeConcrete>;

type SampleValue = Generate<Result<SampledValue, arbitrary::Error>>;

#[derive(Debug)]
pub(crate) struct SampledValue {
    pub value: TokenStream,
    pub contains_unreachable_value: bool,
}

#[derive(Debug)]
struct Arg {
    name: Ident,
    ty: TokenStream,
    sample_value: SampleValue,
}

pub(crate) enum Generate<V> {
    Fn(fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V),
    Box(Box<dyn Fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V>),
}

impl<V> Generate<V> {
    pub(crate) fn generate(&self, ctx: &ConcreteTypes, u: &mut arbitrary::Unstructured<'_>) -> V {
        match self {
            Generate::Fn(f) => f(ctx, u),
            Generate::Box(f) => f(ctx, u),
        }
    }
}

impl<V: std::fmt::Debug> std::fmt::Debug for Generate<V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fn(arg0) => f.debug_tuple("Fn").field(arg0).finish(),
            Self::Box(_) => f.debug_tuple("Box").field(&"<dyn Fn>").finish(),
        }
    }
}

impl<V> From<fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V> for Generate<V> {
    fn from(v: fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V) -> Self {
        Self::Fn(v)
    }
}

impl<V> From<Box<dyn Fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V>> for Generate<V> {
    fn from(v: Box<dyn Fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V>) -> Self {
        Self::Box(v)
    }
}

impl<F: 'static + Fn(&ConcreteTypes, &mut arbitrary::Unstructured<'_>) -> V, V> From<Box<F>>
    for Generate<V>
{
    fn from(value: Box<F>) -> Self {
        Self::Box(value)
    }
}
