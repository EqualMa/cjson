use arbitrary::Arbitrary;
use mutatis::DefaultMutate;
use typed_quote::{IntoTokens, quote};

use crate::{
    program::ProgramContext,
    simple_enum::impl_mutate_for_simple_enum,
    types::{Type, TypeInProgram},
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

pub(crate) enum ValueToProgram<T, VI, VN> {
    FromInput { ty: T, value: VI },
    NotFromInput(VN),
}

impl<T: TypeInProgram, VI: ValueInProgramSized, VN: ValueInProgram> ValueInProgram
    for ValueToProgram<T, VI, VN>
{
    fn ty(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value: _ } => ty.to_ty().into_token_stream2(),
            ValueToProgram::NotFromInput(value) => value.ty().into_token_stream2(),
        }
    }

    fn to_expr_of_ref(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value } => {
                let ty = ty.to_ty();
                let val = value.to_expr_of_ref();
                quote!( ::std::borrow::Borrow::<#ty>::borrow(#val) ).into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_ref().into_token_stream2(),
        }
    }

    fn to_expr_of_box(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value } => {
                let ty = ty.to_ty();
                let val = value.to_expr();
                quote!( ::std::convert::Into::<Box<#ty>>::into(#val) ).into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_box().into_token_stream2(),
        }
    }

    fn to_expr_of_rc(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value } => {
                let ty = ty.to_ty();
                let val = value.to_expr();
                quote!( ::std::convert::Into::<::std::rc::Rc<#ty>>::into(#val) )
                    .into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_rc().into_token_stream2(),
        }
    }

    fn to_expr_of_arc(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value } => {
                let ty = ty.to_ty();
                let val = value.to_expr();
                quote!( ::std::convert::Into::<::std::sync::Arc<#ty>>::into(#val) )
                    .into_token_stream2()
            }
            ValueToProgram::NotFromInput(v) => v.to_expr_of_arc().into_token_stream2(),
        }
    }

    fn to_serde_expr(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value } => value.to_serde_expr().into_token_stream2(),
            ValueToProgram::NotFromInput(value) => value.to_serde_expr().into_token_stream2(),
        }
    }

    fn to_serde_json_value_expr(&self) -> impl IntoTokens {
        match self {
            ValueToProgram::FromInput { ty, value } => {
                value.to_serde_json_value_expr().into_token_stream2()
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
            ValueToProgram::FromInput { ty, value } => {
                ty.generate_sample_inputs(g.as_mut())?;
                () = value.generate_sample_inputs(g.as_mut())?;
                Ok(())
            }
            ValueToProgram::NotFromInput(value) => value.generate_sample_inputs(g),
        }
    }
}

impl<T: TypeInProgram, VI: ValueInProgramSized, VN: ValueInProgramSized> ValueInProgramSized
    for ValueToProgram<T, VI, VN>
{
    fn to_expr(&self) -> impl IntoTokens {
        match self {
            // TODO: we assume VI is VN
            ValueToProgram::FromInput { ty: _, value } => value.to_expr().into_token_stream2(),
            ValueToProgram::NotFromInput(value) => value.to_expr().into_token_stream2(),
        }
    }
}

impl<V: Value> ValueTopLevelMaybeFromInput<V> {
    fn impl_value_to_program<'a, VN, F: FnOnce(&'a V, ProgramContext<'_, '_>) -> VN>(
        &'a self,
        mut ctx: ProgramContext<'_, '_>,
        f: F,
    ) -> ValueToProgram<
        //
        impl use<'a, V, VN, F> + TypeInProgram,
        impl use<'a, V, VN, F> + ValueInProgramSized,
        VN,
    > {
        match self {
            ValueTopLevelMaybeFromInput::TopLevelFromInput(v) => ValueToProgram::FromInput {
                ty: v.as_type().type_to_program(ctx.as_mut()),
                value: v.value_sized_to_program(ctx),
            },
            ValueTopLevelMaybeFromInput::TopLevelNotFromInput(v) => {
                ValueToProgram::NotFromInput(f(v, ctx))
            }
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

    fn value_to_program(&self, ctx: ProgramContext<'_, '_>) -> impl use<'_, V> + ValueInProgram {
        self.impl_value_to_program(ctx, V::value_to_program)
    }
}

impl<V: ValueSized> ValueSized for ValueTopLevelMaybeFromInput<V> {
    type TypeSized = V::TypeSized;
    fn value_sized_to_program(
        &self,
        ctx: ProgramContext<'_, '_>,
    ) -> impl use<'_, V> + ValueInProgramSized {
        self.impl_value_to_program(ctx, V::value_sized_to_program)
    }
}
