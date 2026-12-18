use arbitrary::Arbitrary;
use typed_quote::{IntoTokens, ToTokens, quote};

use crate::{
    program::{DefinedArgument, ProgramContext},
    simple_enum::impl_mutate_for_simple_enum,
    types::{Type, TypeInProgram, TypeNonGeneric},
    utils::my_cow::MyCow,
    value_from_input::ValueFromInput,
    values::{Value, ValueInProgram, ValueInProgramSized, ValueSized},
};

#[derive(
    //
    Debug,
    Clone,
    Arbitrary,
    ::borsh::BorshSerialize,
    ::borsh::BorshDeserialize,
)]
#[arbitrary(bound = "V: Value")]
pub(crate) enum ValueTopLevelMaybeFromInput<V: Value> {
    TopLevelFromInput(ValueFromInput<<<V as Value>::Type as Type>::TopLevelInputType>),
    TopLevelNotFromInput(V),
}

impl_mutate_for_simple_enum!({
    pub(crate) enum ValueTopLevelMaybeFromInput {
        TopLevelFromInput(ValueFromInput<<<V as Value>::Type as Type>::TopLevelInputType>),
        TopLevelNotFromInput(V),
    }

    impl_generics![V: Value];
    type_generics![V];
});

pub(crate) enum ValueToProgram<T: ToTokens, TIP: TypeInProgram, VN> {
    FromInput {
        /// The type of the value, not the input
        ty: T,
        ty_to_program: TIP,
        arg: DefinedArgument,
    },
    NotFromInput(VN),
}

impl<T: ToTokens, TIP: TypeInProgram, VN: ValueInProgram> ValueInProgram
    for ValueToProgram<T, TIP, VN>
{
    fn ty(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, .. } => ty.to_token_stream2(),
            ValueToProgram::NotFromInput(value) => value.ty().into_token_stream2(),
        }
    }

    fn to_expr_of_ref(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, arg, .. } => {
                let arg = arg.name();
                let val = quote!(&#arg);
                quote!( ::std::borrow::Borrow::<#ty>::borrow(#val) ).into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_ref().into_token_stream2(),
        }
    }

    fn to_expr_of_box(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, arg, .. } => {
                let val = arg.name();
                quote!( ::std::convert::Into::<Box<#ty>>::into(#val) ).into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_box().into_token_stream2(),
        }
    }

    fn to_expr_of_rc(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, arg, .. } => {
                let val = arg.name();
                quote!( ::std::convert::Into::<::std::rc::Rc<#ty>>::into(#val) )
                    .into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_rc().into_token_stream2(),
        }
    }

    fn to_expr_of_arc(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, arg, .. } => {
                let val = arg.name();
                quote!( ::std::convert::Into::<::std::sync::Arc<#ty>>::into(#val) )
                    .into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_arc().into_token_stream2(),
        }
    }

    fn to_serde_expr(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, arg, .. } => {
                let arg = arg.name();
                quote!( &#arg ).into_token_stream2()
            }
            ValueToProgram::NotFromInput(value) => value.to_serde_expr().into_token_stream2(),
        }
    }

    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { arg, .. } => {
                let arg = arg.name();
                quote!( ::serde_json::to_value(&#arg).unwrap() ).into_token_stream2()
            }
            ValueToProgram::NotFromInput(value) => {
                value.to_serde_json_value_expr().into_token_stream2()
            }
        }
    }

    fn generate_sample_inputs(
        &self,
        mut g: crate::program::GeneratingSampleInputs<'_>,
    ) -> mutatis::Result<()> {
        match self {
            ValueToProgram::FromInput {
                ty: _,
                arg,
                ty_to_program,
            } => {
                let ty = ty_to_program.generate_sample_inputs(g.as_mut())?;

                let ty_input: <TIP::TypeNonGeneric as TypeNonGeneric>::TopLevelInputTypeNonGeneric =
                    <TIP::TypeNonGeneric as Type>::type_into_top_level_input(ty.as_ref());

                g.generate_sample_argument(arg.index(), &ty_input)
            }
            ValueToProgram::NotFromInput(value) => value.generate_sample_inputs(g),
        }
    }
}

impl<T: ToTokens, TIP: TypeInProgram, VN: ValueInProgramSized> ValueInProgramSized
    for ValueToProgram<T, TIP, VN>
{
    fn to_expr(&self) -> impl IntoTokens {
        match self {
            // TODO: we assume VI is VN
            ValueToProgram::FromInput { arg, .. } => arg.name().into_token_stream2(),
            ValueToProgram::NotFromInput(value) => value.to_expr().into_token_stream2(),
        }
    }
}

impl<V: Value> Value for ValueTopLevelMaybeFromInput<V> {
    type Type = V::Type;
    fn ty(&self) -> Self::Type {
        match self {
            Self::TopLevelFromInput(val) => <V::Type>::type_from_top_level_input(val.as_type()),
            Self::TopLevelNotFromInput(val) => val.ty(),
        }
    }
    fn arbitrary_value_of_type(
        ty: &Self::Type,
        u: &mut arbitrary::Unstructured<'_>,
    ) -> arbitrary::Result<Self> {
        if u.arbitrary::<bool>()? {
            let ty = <V::Type>::type_into_top_level_input(ty);
            Ok(Self::TopLevelFromInput(ValueFromInput::new(ty)))
        } else {
            V::arbitrary_value_of_type(ty, u).map(Self::TopLevelNotFromInput)
        }
    }

    fn generate_value_of_type(
        ty: &Self::Type,
        limit: &mut crate::default_mutator::Limit,
        cx: &mut mutatis::Context,
    ) -> mutatis::Result<Self> {
        if cx.rng().gen_bool() {
            let ty = <V::Type>::type_into_top_level_input(ty);
            Ok(Self::TopLevelFromInput(ValueFromInput::new(ty)))
        } else {
            V::generate_value_of_type(ty, limit, cx).map(Self::TopLevelNotFromInput)
        }
    }

    fn mutate_without_mutating_type(
        &mut self,
        limit: &mut crate::default_mutator::Limit,
        mutations: &mut mutatis::Candidates<'_>,
    ) -> mutatis::Result<()> {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(v) => {
                v.mutate_without_mutating_type(limit, mutations)
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(v) => {
                v.mutate_without_mutating_type(limit, mutations)
            }
        }
    }

    fn value_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V> + ValueInProgram {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(v) => {
                let ty_to_program = MyCow::Borrowed(ty);
                let ty = ty.to_ty().into_token_stream2();
                let ref_ty = &ty;
                let ty_input = quote!( <#ref_ty as ::cjson_fuzz_tests::TypeFromInput>::InputType );

                let arg = ctx.define_arg(ty_input.into_token_stream2());

                ValueToProgram::FromInput {
                    ty,
                    arg,
                    ty_to_program,
                }
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(v) => {
                ValueToProgram::NotFromInput(V::value_to_program(v, ty, ctx))
            }
        }
    }
}

impl<V: ValueSized> ValueSized for ValueTopLevelMaybeFromInput<V> {
    type TypeSized = V::TypeSized;
    fn value_sized_to_program<'a, 'b>(
        &'a self,
        ty: &'a <Self::Type as Type>::TypeToProgram<'b>,
        mut ctx: ProgramContext<'_, '_>,
    ) -> impl use<'a, 'b, V> + ValueInProgramSized {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(v) => {
                let ty_to_program = MyCow::Borrowed(ty);
                // TODO: we assume V::TypeSized is its input type
                let ty = ty.to_ty().into_token_stream2();
                let arg = ctx.define_arg(ty.clone());
                ValueToProgram::FromInput {
                    ty,
                    arg,
                    ty_to_program,
                }
            }
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(v) => {
                ValueToProgram::NotFromInput(V::value_sized_to_program(v, ty, ctx))
            }
        }
    }
}
