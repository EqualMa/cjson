use arbitrary::Arbitrary;

use crate::types::TupleOf;

struct Program {}

enum EnumOrStruct<FT> {
    Enum(Enum<FT>),
    Struct(Struct<FT>),
}

#[derive(Arbitrary)]
struct Enum<FT> {
    variants: Vec<Struct<FT>>,
}

#[derive(Arbitrary)]
enum Struct<FT> {
    /// struct T;
    Unit,
    /// struct T();
    Unnamed(Option<TupleOf<Field<FT>>>),
    /// struct T {}
    Named(Vec<Field<FT>>),
}

#[derive(Arbitrary)]
struct Field<FT> {
    ty: FT,
}

pub(crate) fn arbitrary_rust_string_literal(
    u: &mut arbitrary::Unstructured<'_>,
) -> arbitrary::Result<proc_macro2::Literal> {
    Ok(proc_macro2::Literal::string(<&str>::arbitrary(u)?))
}
