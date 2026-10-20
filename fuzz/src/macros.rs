use arbitrary::Arbitrary;
use mutatis::Mutate;
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, quote, tokens::IterTokens};

use crate::{
    program::ProgramContext,
    traits::{self, Trait},
    types::Type,
    values::{JsonNumber, Value, ValueSized as _},
};

use self::maybe_with_trailing_punct::{MaybeWithTrailingComma, MaybeWithTrailingSemicolon};

mod mutate;

trait ToTokenStream2 {
    fn to_token_stream2(&self) -> TokenStream;
}

pub(crate) trait ToProgram {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_, Self> + IntoTokens;
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct JsonWriteSource {
    json: MacroJson,
}

impl ToProgram for JsonWriteSource {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        self.json.to_program(ctx)
    }
}

impl JsonWriteSource {
    pub(crate) fn to_serde_json_value(
        &self,
        ctx: &mut ProgramContext,
    ) -> impl use<'_> + IntoTokens {
        self.json.to_serde_json_value(ctx)
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJson(MacroJsonInner);

impl ToProgram for MacroJson {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        match &self.0 {
            MacroJsonInner::Literal(literal) => literal.to_token_stream2(),
            MacroJsonInner::WellKnownIdent(well_known_ident) => well_known_ident.to_token_stream2(),
            MacroJsonInner::Array(arr) => arr.to_program(ctx).into_token_stream2(),
            MacroJsonInner::Object(obj) => obj.to_program(ctx).into_token_stream2(),
            MacroJsonInner::RuntimeValue(runtime_value) => {
                runtime_value.to_program(ctx).into_token_stream2()
            }
        }
    }
}

impl MacroJson {
    fn to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let val_ser = match &self.0 {
            MacroJsonInner::Literal(this) => this.to_token_stream2(),
            MacroJsonInner::WellKnownIdent(this) => this.to_serde().into_token_stream2(),
            MacroJsonInner::Array(this) => {
                return this.to_serde_json_value(ctx).into_token_stream2();
            }
            MacroJsonInner::Object(this) => {
                return this.to_serde_json_value(ctx).into_token_stream2();
            }
            MacroJsonInner::RuntimeValue(this) => {
                return this.to_serde_json_value(ctx).into_token_stream2();
            }
        };

        quote!( ::serde_json::to_value(&(#val_ser)).unwrap() ).into_token_stream2()
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) enum MacroJsonInner {
    Literal(Literal),
    WellKnownIdent(WellKnownIdent),
    Array(MacroJsonArray),
    Object(MacroJsonObject),
    RuntimeValue(MacroJsonRuntimeValue),
    // ConstBlock // TODO:
    // well known macro
}

#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJsonArray(MaybeWithTrailingComma<MacroJsonArraySegment>);

impl ToProgram for MacroJsonArray {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let ts = self.0.to_program(ctx);
        quote!( [#ts] ).into_token_stream2()
    }
}

impl MacroJsonArray {
    fn to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let segments = self.0.items();

        if segments.is_empty() {
            return quote!(Vec::<::serde_json::Value>::new()).into_token_stream2();
        }

        let ts = IterTokens(segments.iter().map(|seg| match seg {
            MacroJsonArraySegment::Expand(arr) => {
                let arr = arr.to_serde(ctx);
                quote!(
                    // We know #arr is of type Vec<serde_json::Value>
                    arr.extend(#arr);
                )
                .into_token_stream2()
            }
            MacroJsonArraySegment::Item(val) => {
                let val = val.to_serde_json_value(ctx);
                quote!(
                    arr.push(#val);
                )
                .into_token_stream2()
            }
        }));
        quote!({
            let mut arr = Vec::<::serde_json::Value>::new();
            #ts
            arr
        })
        .into_token_stream2()
    }

    fn to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let vec = self.to_serde(ctx);
        quote!( ::serde_json::Value::Array(#vec) )
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
enum MacroJsonArraySegment {
    Expand(MacroJsonArray),
    Item(MacroJson),
}

impl ToProgram for MacroJsonArraySegment {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        match self {
            MacroJsonArraySegment::Expand(arr) => {
                let arr = arr.to_program(ctx);
                quote!(.. #arr).into_token_stream2()
            }
            MacroJsonArraySegment::Item(item) => item.to_program(ctx).into_token_stream2(),
        }
    }
}

#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJsonObject(MaybeWithTrailingSemicolon<MacroJsonObjectSegment>);

impl ToProgram for MacroJsonObject {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let ts = self.0.to_program(ctx);
        quote!( {#ts} ).into_token_stream2()
    }
}

impl MacroJsonObject {
    fn to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let segments = self.0.items();
        if segments.is_empty() {
            return quote!(::serde_json::Map::new()).into_token_stream2();
        }
        let ts = IterTokens(segments.iter().map(|seg| match seg {
            MacroJsonObjectSegment::Expand(obj) => {
                let obj = obj.to_serde(ctx);
                quote!(
                    // We know #obj is of type serde_json::Map
                    obj.extend(#obj);
                )
                .into_token_stream2()
            }
            MacroJsonObjectSegment::Kv(MacroJsonObjectKv { key, value }) => {
                let key = key.to_serde(ctx);
                let value = value.to_serde_json_value(ctx);
                quote!({
                    let key = #key;
                    let value = #value;

                    let key = ::serde_json::to_value(key);
                    let Ok(::serde_json::Value::String(key)) = key else {
                        panic!("invalid key: {key:?}")
                    };

                    obj.insert(key, value);
                })
                .into_token_stream2()
            }
        }));
        quote!({
            let mut obj = ::serde_json::Map::new();
            #ts
            obj
        })
        .into_token_stream2()
    }

    fn to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let obj = self.to_serde(ctx);
        quote!( ::serde_json::Value::Object(#obj) )
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
enum MacroJsonObjectSegment {
    Expand(MacroJsonObject),
    // ExpandRuntime(), // TODO:
    Kv(MacroJsonObjectKv),
}

impl ToProgram for MacroJsonObjectSegment {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        match self {
            Self::Expand(obj) => {
                let obj = obj.to_program(ctx);
                quote!(.. #obj).into_token_stream2()
            }
            Self::Kv(kv) => kv.to_program(ctx).into_token_stream2(),
        }
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
struct MacroJsonObjectKv {
    key: MacroJsonObjectKey,
    value: MacroJson,
}

impl ToProgram for MacroJsonObjectKv {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        let Self { key, value } = self;
        let key = key.to_program(ctx);
        let value = value.to_program(ctx);
        quote!(#key = #value)
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
enum MacroJsonObjectKey {
    StringLiteral(StringLiteral),
    // TODO: (runtime_key) as RuntimeKeyType
    // TODO: json_string!()
}

impl ToProgram for MacroJsonObjectKey {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        _ = ctx;
        match self {
            MacroJsonObjectKey::StringLiteral(this) => this.to_token_stream2(),
        }
    }
}

impl MacroJsonObjectKey {
    fn to_serde(&self, ctx: &mut ProgramContext) -> impl use<'_> + IntoTokens {
        _ = ctx;
        match self {
            MacroJsonObjectKey::StringLiteral(this) => this.to_token_stream2(),
        }
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) enum Literal {
    Bool(bool),
    Number(JsonNumber),
    String(StringLiteral),
}
impl Literal {
    fn to_token_stream2(&self) -> TokenStream {
        match self {
            Literal::Bool(b) => {
                if *b {
                    quote!(true).into_token_stream2()
                } else {
                    quote!(false).into_token_stream2()
                }
            }
            Literal::Number(num) => num.to_literal_suffixed().into_token_stream2(),
            Literal::String(s) => s.to_token_stream2(),
        }
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) enum WellKnownIdent {
    Null,
}

impl WellKnownIdent {
    fn to_token_stream2(&self) -> TokenStream {
        match self {
            WellKnownIdent::Null => quote!(null).into_token_stream2(),
        }
    }
    fn to_serde(&self) -> impl IntoTokens {
        match self {
            WellKnownIdent::Null => quote!(::cjson::values::Null),
        }
    }
}

#[derive(Debug, Clone, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJsonRuntimeValue {
    #[cfg_attr(not(remove), borsh(skip))] // TODO: remove
    value: <<traits::IntoJson as Trait>::Types as Type>::ValueMaybeFromInput,
    gen_as_type: bool,
}

#[cfg(not(remove))] // TODO: remove
impl Default for <<traits::IntoJson as Trait>::Types as Type>::ValueMaybeFromInput {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(remove)]
const _: () = {
    // impl mutatis::DefaultMutate for MacroJsonRuntimeValue {
    //     type DefaultMutate =
    //         MacroJsonRuntimeValueMutator<MMM, <bool as mutatis::DefaultMutate>::DefaultMutate>;
    // }

    type A = <<traits::IntoJson as Trait>::Types as Type>::ValueMaybeFromInput;
    #[derive(Default)]
    pub struct MMM;

    impl mutatis::Mutate<A> for MMM {
        fn mutate(
            &mut self,
            mutations: &mut mutatis::Candidates<'_>,
            value: &mut A,
        ) -> mutatis::Result<()> {
            todo!()
        }
    }
    impl mutatis::DefaultMutate for A {
        type DefaultMutate = MMM;
    }

    impl mutatis::Generate<A> for MMM {
        fn generate(&mut self, context: &mut mutatis::Context) -> mutatis::Result<A> {
            todo!()
        }
    }
};

impl MacroJsonRuntimeValue {
    fn to_program(&self, ctx: &mut ProgramContext) -> impl IntoTokens {
        let ty = self.value.ty();
        let ty = ty.type_to_program(ctx);

        let val = self.value.value_to_program(ctx);

        let ty;
        let as_ty = if self.gen_as_type {
            ty = self.value.ty();
            let ty = ty.type_to_program(ctx);
            Some(quote!( as #ty ))
        } else {
            None
        }
        .into_token_stream2();
        quote!( (#val) #as_ty )
    }

    fn to_serde_json_value(&self, ctx: &mut ProgramContext) -> impl IntoTokens {
        self.value.value_to_serde_json_value(ctx)
    }
}

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct StringLiteral(String);
impl StringLiteral {
    fn to_literal2(&self) -> proc_macro2::Literal {
        proc_macro2::Literal::string(&self.0)
    }
    fn to_token_stream2(&self) -> TokenStream {
        self.to_literal2().into_token_stream2()
    }
}

mod maybe_with_trailing_punct;
