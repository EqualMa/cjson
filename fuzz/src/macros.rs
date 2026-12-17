use arbitrary::Arbitrary;
use mutatis::Mutate;
use proc_macro2::TokenStream;
use typed_quote::{IntoTokens, ToTokens, quote, tokens::IterTokens};

use crate::{
    default_mutator::{
        DefaultMutateWithNoLimit, GenerateWithNoLimit, MutateWithNoLimit, ValueWithConstLimit,
    },
    macros::maybe_with_trailing_punct::MaybeWithTrailingToProgram,
    program::{GeneratingSampleInputs, ProgramContext},
    simple_enum::{define_simple_enum, impl_mutate_for_simple_enum},
    traits::{self, Trait},
    types::Type,
    values::{JsonNumber, Value, ValueInProgram, ValueInProgramSized, ValueSized as _},
};

use self::maybe_with_trailing_punct::{MaybeWithTrailingComma, MaybeWithTrailingSemicolon};

trait ToTokenStream2 {
    fn to_token_stream2(&self) -> TokenStream;
}

pub(crate) trait AnythingInProgram {
    fn to_tokens(&self) -> impl IntoTokens;
    fn to_serde(&self) -> impl IntoTokens;
    fn to_serde_json_value(&self) -> impl IntoTokens {
        let val_ser = self.to_serde();
        quote!( ::serde_json::to_value(&(#val_ser)).unwrap() )
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> ::mutatis::Result<()>;
}

impl<T: ?Sized + AnythingInProgram> AnythingInProgram for Box<T> {
    fn to_tokens(&self) -> impl IntoTokens {
        T::to_tokens(self)
    }

    fn to_serde(&self) -> impl IntoTokens {
        T::to_serde(self)
    }

    fn to_serde_json_value(&self) -> impl IntoTokens {
        T::to_serde_json_value(self)
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        T::generate_sample_inputs(self, g)
    }
}

impl<T: ?Sized + ErasedAnythingInProgram> AnythingInProgram for ValueOfErasedAnythingInProgram<T> {
    fn to_tokens(&self) -> impl IntoTokens {
        T::erased_to_tokens(&self.0)
    }

    fn to_serde(&self) -> impl IntoTokens {
        T::erased_to_serde(&self.0)
    }

    fn to_serde_json_value(&self) -> impl IntoTokens {
        T::erased_to_serde_json_value(&self.0)
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        T::erased_generate_sample_inputs(&self.0, g)
    }
}

pub(crate) trait ErasedAnythingInProgram {
    fn erased_to_tokens(&self) -> TokenStream;
    fn erased_to_serde(&self) -> TokenStream;
    fn erased_to_serde_json_value(&self) -> TokenStream;
    fn erased_generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()>;

    fn box_erased<'a>(self) -> Box<ValueOfErasedAnythingInProgram<dyn 'a + ErasedAnythingInProgram>>
    where
        Self: Sized + 'a,
    {
        Box::new(ValueOfErasedAnythingInProgram(self)) as _
    }
}

impl<T: AnythingInProgram> ErasedAnythingInProgram for T {
    fn erased_to_tokens(&self) -> TokenStream {
        T::to_tokens(self).into_token_stream2()
    }

    fn erased_to_serde(&self) -> TokenStream {
        T::to_serde(self).into_token_stream2()
    }

    fn erased_to_serde_json_value(&self) -> TokenStream {
        T::to_serde_json_value(self).into_token_stream2()
    }

    fn erased_generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        T::generate_sample_inputs(self, g)
    }
}

pub(crate) struct ValueOfErasedAnythingInProgram<T: ?Sized + ErasedAnythingInProgram>(pub T);

pub(crate) struct VerbatimInProgram<T: ?Sized + ToTokens>(pub T);

impl<T: ?Sized + ToTokens> AnythingInProgram for VerbatimInProgram<T> {
    fn to_tokens(&self) -> impl IntoTokens {
        &self.0
    }

    fn to_serde(&self) -> impl IntoTokens {
        &self.0
    }

    fn generate_sample_inputs(&self, _: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        Ok(())
    }
}

pub(crate) struct InProgram<TS: ToTokens, TSerde: ?Sized + ToTokens> {
    ts: TS,
    serde: TSerde,
}

impl<TS: ToTokens, TSerde: ?Sized + ToTokens> AnythingInProgram for InProgram<TS, TSerde> {
    fn to_tokens(&self) -> impl IntoTokens {
        &self.ts
    }

    fn to_serde(&self) -> impl IntoTokens {
        &self.serde
    }

    fn generate_sample_inputs(&self, _: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        Ok(())
    }
}

pub(crate) trait ToProgram {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_, Self> + AnythingInProgram;
}

const LIMIT: usize = 2usize.pow(9);

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub struct JsonWriteSource {
    #[mutatis(default_mutate = true)]
    json: ValueWithConstLimit<MacroJson, LIMIT>,
}

impl ToProgram for JsonWriteSource {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        self.json.to_program(ctx)
    }
}

#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJson(MacroJsonInner);

impl_mutate_for_simple_enum!({
    pub(crate) struct MacroJson { 0: MacroJsonInner }
});

impl_mutate_for_simple_enum!({
    pub(crate) struct MacroJsonArray { 0: MaybeWithTrailingComma<MacroJsonArraySegment> }
});

impl_mutate_for_simple_enum!({
    pub(crate) struct MacroJsonObject { 0: MaybeWithTrailingSemicolon<MacroJsonObjectSegment> }
});

impl ToProgram for MacroJson {
    fn to_program(&self, ctx: ProgramContext) -> impl use<'_> + AnythingInProgram {
        match &self.0 {
            MacroJsonInner::Literal(literal) => {
                VerbatimInProgram(literal.to_token_stream2()).box_erased()
            }
            MacroJsonInner::WellKnownIdent(well_known_ident) => {
                well_known_ident.to_program().box_erased()
            }
            MacroJsonInner::Array(arr) => arr.to_program(ctx).box_erased(),
            MacroJsonInner::Object(obj) => obj.to_program(ctx).box_erased(),
            MacroJsonInner::RuntimeValue(runtime_value) => {
                runtime_value.to_program(ctx).box_erased()
            }
        }
    }
}

macro_rules! before_mutate {
    ($EnumName:ident, $self:ident, $limit:ident, $mutations:ident, $value:ident $(,)?) => {
        #[cfg(trace_fuzz_mutate)]
        eprintln!(
            "mutating {} type={}",
            stringify!($EnumName),
            std::any::type_name_of_val($value),
        );

        if $limit.limited() {
            return Ok(());
        }
        _ = $limit.acquire();
    };
}

#[cfg(trace_fuzz_mutate)]
fn generate_helper<T>(msg: &str) -> Option<T> {
    eprintln!("generating {msg} type={}", std::any::type_name::<T>());
    None
}

macro_rules! before_generate {
    ($EnumName:ident, $self:ident, $limit:ident, $cx:ident $(,)?) => {
        #[cfg(trace_fuzz_mutate)]
        if let Some(v) = generate_helper(stringify!($EnumName)) {
            return Ok(v);
        }

        if $limit.acquire().is_err() {
            let mut m = MacroJsonInnerLimitedGeneratedMutator::new(
                //
                &mut $self.Literal,
                &mut $self.WellKnownIdent,
            );
            return <_ as ::mutatis::Generate<MacroJsonInnerLimitedGenerated>>::generate(
                &mut m, $cx,
            )
            .map(From::from);
        }
    };
}

macro_rules! define_simple_enum_acquire_limit {
    (
        $(#$attr:tt)*
        $vis:vis enum $EnumName:ident $enum_body:tt
    ) => {
        $(#$attr)*
        $vis enum $EnumName $enum_body

        crate::simple_enum::impl_mutate_for_simple_enum! {{
            $vis enum $EnumName $enum_body
            DefaultMutateWrapper![crate::default_mutator::LazyMutator];
            before_mutate![before_mutate!];
            before_generate![before_generate!];
        }}
    };
}

define_simple_enum_acquire_limit! {
#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) enum MacroJsonInner {
    Literal(Literal),
    WellKnownIdent(WellKnownIdent),
    Array(MacroJsonArray),
    Object(MacroJsonObject),
    RuntimeValue(MacroJsonRuntimeValue),
    // ConstBlock // TODO:
    // well known macro
}
}

#[derive(Mutate)]
enum MacroJsonInnerLimitedGenerated {
    Literal(Literal),
    WellKnownIdent(WellKnownIdent),
    ArrayEmpty,
    ObjectEmpty,
    // RuntimeValue(MacroJsonRuntimeValue),
}

impl From<MacroJsonInnerLimitedGenerated> for MacroJsonInner {
    fn from(value: MacroJsonInnerLimitedGenerated) -> Self {
        match value {
            MacroJsonInnerLimitedGenerated::Literal(this) => Self::Literal(this),
            MacroJsonInnerLimitedGenerated::WellKnownIdent(this) => Self::WellKnownIdent(this),
            MacroJsonInnerLimitedGenerated::ArrayEmpty => Self::Array(Default::default()),
            MacroJsonInnerLimitedGenerated::ObjectEmpty => Self::Object(Default::default()),
        }
    }
}

#[derive(Debug, Default, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJsonArray(MaybeWithTrailingComma<MacroJsonArraySegment>);

pub(crate) struct MacroJsonArrayToProgram<'a, TP: AnythingInProgram, P: ToTokens>(
    MaybeWithTrailingToProgram<'a, MacroJsonArraySegment, TP, P>,
);

impl<TP: AnythingInProgram, P: ToTokens> AnythingInProgram for MacroJsonArrayToProgram<'_, TP, P> {
    fn to_tokens(&self) -> impl IntoTokens {
        let ts = self.0.to_tokens();
        quote!( [#ts] )
    }

    fn to_serde(&self) -> impl IntoTokens {
        let segments = &self.0.segments;

        if segments.is_empty() {
            return quote!(Vec::<::serde_json::Value>::new()).into_token_stream2();
        }

        let ts = IterTokens(segments.iter().map(|(seg, seg_in_program)| match seg {
            MacroJsonArraySegment::Expand(arr) => {
                let arr = seg_in_program.to_serde();
                quote!(
                    // We know #arr is of type Vec<serde_json::Value>
                    arr.extend(#arr);
                )
                .into_token_stream2()
            }
            MacroJsonArraySegment::Item(val) => {
                let val = seg_in_program.to_serde_json_value();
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

    fn to_serde_json_value(&self) -> impl IntoTokens {
        let vec = self.to_serde();
        quote!( ::serde_json::Value::Array(#vec) )
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        self.0.generate_sample_inputs(g)
    }
}

impl ToProgram for MacroJsonArray {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        MacroJsonArrayToProgram(self.0.to_program(ctx))
    }
}

define_simple_enum! {
#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
enum MacroJsonArraySegment {
    Expand(MacroJsonArray),
    Item(MacroJson),
}
}

enum MacroJsonArraySegmentToProgram<E, I> {
    Expand(E),
    Item(I),
}

impl<E: AnythingInProgram, I: AnythingInProgram> AnythingInProgram
    for MacroJsonArraySegmentToProgram<E, I>
{
    fn to_tokens(&self) -> impl IntoTokens {
        match self {
            Self::Expand(this) => {
                let arr = this.to_tokens();
                quote!(.. #arr).into_token_stream2()
            }
            Self::Item(this) => this.to_tokens().into_token_stream2(),
        }
    }

    fn to_serde(&self) -> impl IntoTokens {
        match self {
            Self::Expand(this) => this.to_serde().into_token_stream2(),
            Self::Item(this) => this.to_serde().into_token_stream2(),
        }
    }

    fn to_serde_json_value(&self) -> impl IntoTokens {
        match self {
            Self::Expand(this) => this.to_serde_json_value().into_token_stream2(),
            Self::Item(this) => this.to_serde_json_value().into_token_stream2(),
        }
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        match self {
            Self::Expand(this) => this.generate_sample_inputs(g),
            Self::Item(this) => this.generate_sample_inputs(g),
        }
    }
}

impl ToProgram for MacroJsonArraySegment {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        match self {
            Self::Expand(this) => MacroJsonArraySegmentToProgram::Expand(this.to_program(ctx)),
            Self::Item(this) => MacroJsonArraySegmentToProgram::Item(this.to_program(ctx)),
        }
    }
}

#[derive(Debug, Default, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJsonObject(MaybeWithTrailingSemicolon<MacroJsonObjectSegment>);

pub(crate) struct MacroJsonObjectToProgram<'a, TP: AnythingInProgram, P: ToTokens>(
    MaybeWithTrailingToProgram<'a, MacroJsonObjectSegment, TP, P>,
);

impl<'a, TP: AnythingInProgram, P: ToTokens> AnythingInProgram
    for MacroJsonObjectToProgram<'a, TP, P>
{
    fn to_tokens(&self) -> impl IntoTokens {
        let ts = self.0.to_tokens();
        quote!( {#ts} )
    }

    fn to_serde(&self) -> impl IntoTokens {
        let segments = &self.0.segments;
        if segments.is_empty() {
            return quote!(::serde_json::Map::new()).into_token_stream2();
        }
        let ts = IterTokens(segments.iter().map(|(seg, seg_in_program)| match seg {
            MacroJsonObjectSegment::Expand(..) => {
                let obj = seg_in_program.to_serde();
                quote!(
                    // We know #obj is of type serde_json::Map
                    obj.extend(#obj);
                )
                .into_token_stream2()
            }
            MacroJsonObjectSegment::Kv(MacroJsonObjectKv { .. }) => {
                let kv = seg_in_program.to_serde();
                quote!({
                    // We know #kv is of type (impl Serialize, serde_json::Value)
                    let (key, value) = #kv;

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

    fn to_serde_json_value(&self) -> impl IntoTokens {
        let obj = self.to_serde();
        quote!( ::serde_json::Value::Object(#obj) )
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        self.0.generate_sample_inputs(g)
    }
}

impl ToProgram for MacroJsonObject {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        MacroJsonObjectToProgram(self.0.to_program(ctx))
    }
}

define_simple_enum! {
#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
enum MacroJsonObjectSegment {
    Expand(MacroJsonObject),
    // ExpandRuntime(), // TODO:
    Kv(MacroJsonObjectKv),
}
}

impl ToProgram for MacroJsonObjectSegment {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        match self {
            Self::Expand(this) => MacroJsonObjectSegmentToProgram::Expand(this.to_program(ctx)),
            Self::Kv(this) => MacroJsonObjectSegmentToProgram::Kv(this.to_program(ctx)),
        }
    }
}

enum MacroJsonObjectSegmentToProgram<
    E: AnythingInProgram,
    K: AnythingInProgram,
    V: AnythingInProgram,
> {
    Expand(E),
    // ExpandRuntime(), // TODO:
    Kv(MacroJsonObjectKvToProgram<K, V>),
}

impl<E: AnythingInProgram, K: AnythingInProgram, V: AnythingInProgram> AnythingInProgram
    for MacroJsonObjectSegmentToProgram<E, K, V>
{
    fn to_tokens(&self) -> impl IntoTokens {
        match self {
            Self::Expand(obj) => {
                let obj = obj.to_tokens();
                quote!(.. #obj).into_token_stream2()
            }
            Self::Kv(kv) => kv.to_tokens().into_token_stream2(),
        }
    }

    fn to_serde(&self) -> impl IntoTokens {
        match self {
            MacroJsonObjectSegmentToProgram::Expand(this) => this.to_serde().into_token_stream2(),
            MacroJsonObjectSegmentToProgram::Kv(MacroJsonObjectKvToProgram { key, value }) => {
                let key = key.to_serde();
                let value = value.to_serde_json_value();
                quote!( (#key, #value) ).into_token_stream2()
            }
        }
    }

    fn to_serde_json_value(&self) -> impl IntoTokens {
        match self {
            MacroJsonObjectSegmentToProgram::Expand(this) => {
                this.to_serde_json_value().into_token_stream2()
            }
            MacroJsonObjectSegmentToProgram::Kv(MacroJsonObjectKvToProgram { key, value }) => {
                let key = key.to_serde_json_value();
                let value = value.to_serde_json_value();
                quote!(::serde_json::Value::Array(vec![#key, #value])).into_token_stream2()
            }
        }
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        match self {
            Self::Expand(this) => this.generate_sample_inputs(g),
            Self::Kv(this) => this.generate_sample_inputs(g),
        }
    }
}

#[derive(Debug, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
struct MacroJsonObjectKv {
    key: MacroJsonObjectKey,
    value: MacroJson,
}

impl_mutate_for_simple_enum!({
    struct MacroJsonObjectKv {
        key: MacroJsonObjectKey,
        value: MacroJson,
    }
});

struct MacroJsonObjectKvToProgram<K, V> {
    key: K,
    value: V,
}

impl<K: AnythingInProgram, V: AnythingInProgram> MacroJsonObjectKvToProgram<K, V> {
    fn to_tokens(&self) -> impl IntoTokens {
        let Self { key, value } = self;
        let key = key.to_tokens();
        let value = value.to_tokens();
        quote!(#key = #value)
    }

    fn generate_sample_inputs(&self, mut g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        let Self { key, value } = self;
        () = key.generate_sample_inputs(g.as_mut())?;
        () = value.generate_sample_inputs(g.as_mut())?;
        Ok(())
    }
}

impl MacroJsonObjectKv {
    fn to_program(
        &self,
        mut ctx: ProgramContext<'_, '_>,
    ) -> MacroJsonObjectKvToProgram<
        impl use<'_> + AnythingInProgram,
        impl use<'_> + AnythingInProgram,
    > {
        let Self { key, value } = self;
        let key = key.to_program(ctx.as_mut());
        let value = value.to_program(ctx);
        MacroJsonObjectKvToProgram { key, value }
    }
}

define_simple_enum! {
#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
enum MacroJsonObjectKey {
    StringLiteral(StringLiteral),
    // TODO: (runtime_key) as RuntimeKeyType
    // TODO: json_string!()
}
}

impl ToProgram for MacroJsonObjectKey {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        _ = ctx;
        match self {
            MacroJsonObjectKey::StringLiteral(this) => VerbatimInProgram(this.to_token_stream2()),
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

impl MutateWithNoLimit for LiteralMutator {}
impl GenerateWithNoLimit for LiteralMutator {}
impl DefaultMutateWithNoLimit for Literal {}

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

impl MutateWithNoLimit for WellKnownIdentMutator {}
impl GenerateWithNoLimit for WellKnownIdentMutator {}
impl DefaultMutateWithNoLimit for WellKnownIdent {}

impl WellKnownIdent {
    fn to_program(&self) -> impl AnythingInProgram {
        match self {
            WellKnownIdent::Null => InProgram {
                ts: quote!(null),
                serde: quote!(::cjson::values::Null),
            },
        }
    }
}

type ValueOfIntoJson = <<traits::IntoJson as Trait>::Types as Type>::ValueMaybeFromInput;

#[derive(Debug, Clone, Arbitrary, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
pub(crate) struct MacroJsonRuntimeValue {
    value: ValueOfIntoJson,
    gen_as_type: bool,
}

impl_mutate_for_simple_enum!({
    pub(crate) struct MacroJsonRuntimeValue {
        value: ValueOfIntoJson,
        gen_as_type: bool,
    }
});

pub(crate) struct MacroJsonRuntimeValueToProgram<V> {
    value: V,
    gen_as_type: bool,
}

impl<V: ValueInProgramSized> AnythingInProgram for MacroJsonRuntimeValueToProgram<V> {
    fn to_tokens(&self) -> impl IntoTokens {
        let val = self.value.to_expr();

        let ty;
        let as_ty = if self.gen_as_type {
            ty = self.value.ty();
            Some(quote!( as #ty ))
        } else {
            None
        }
        .into_token_stream2();

        quote!( (#val) #as_ty )
    }

    fn to_serde(&self) -> impl IntoTokens {
        self.value.to_serde_expr()
    }

    fn to_serde_json_value(&self) -> impl IntoTokens {
        self.value.to_serde_json_value_expr()
    }

    fn generate_sample_inputs(&self, g: GeneratingSampleInputs<'_>) -> mutatis::Result<()> {
        self.value.generate_sample_inputs(g)
    }
}

impl ToProgram for MacroJsonRuntimeValue {
    fn to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_> + AnythingInProgram {
        let val = self.value.value_sized_to_program(ctx);
        MacroJsonRuntimeValueToProgram {
            value: val,
            gen_as_type: self.gen_as_type,
        }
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

impl MutateWithNoLimit for StringLiteralMutator {}
impl GenerateWithNoLimit for StringLiteralMutator {}
impl DefaultMutateWithNoLimit for StringLiteral {}

mod maybe_with_trailing_punct;

#[cfg(test)]
mod tests;
