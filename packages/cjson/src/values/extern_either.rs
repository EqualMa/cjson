use crate::ser::{IntoJson, ToJson, helpers::json_fns, json_kinds};

use either::Either;

macro_rules! impl_for_const_state {
    ($Ty:ty, tokens $tokens:tt) => {
        impl crate::r#const::HasConstState for $Ty {
            const STATE: crate::r#const::State = crate::__private_json_concat_compile_time_tokens_state! {
                (crate::r#const::State::INIT) $tokens
            };
        }
        impl $Ty {
            const CHUNK:crate::r#const::ContentfulFirstChunkOfObjectAsStr<'_, $Ty>=const {
                    crate::__private::write::NonEmptyObject::ContentfulFirstChunkAsArray::<{
                        crate::__private_json_concat_compile_time_tokens_len!{
                            $tokens
                        }
                    },$Ty, >::from_array_vec({
                        let mut buf = crate::r#const::StatedChunkBuf::new(crate::r#const::State::INIT);
                        crate::__private_json_concat_compile_time_tokens_buf!{
                            buf $tokens
                        }
                        buf
                    })
                }.as_str();
        }
    };
    ($Ty:ty, key $paren_key:tt) => {
        impl_for_const_state! {
            $Ty,
            tokens
            [
                left_brace()double_quote()
                json_string_fragment $paren_key
                double_quote()colon()
            ]
        }
    };
}

enum StateAfterLeftColon {}
enum StateAfterRightColon {}

impl_for_const_state!(StateAfterLeftColon, key("Left"));
impl_for_const_state!(StateAfterRightColon, key("Right"));

impl<A: IntoJson, B: IntoJson> IntoJson for Either<A, B> {
    type JsonKind = json_kinds::Object;
    json_fns!({
        json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
        use trait_mod;
        async |self, w| {
            use trait_mod::{
                CONSUME_JSON_CHUNKS as _, CONSUME_JSON_CHUNKS_FROM_INIT as _, await_, await_try,
            };
            match self {
                Either::Left(this) => {
                    let w = w.start_to_consume_chunks_of_non_empty_object(());
                    let w =
                        await_try!(w.consume_contentful_first_chunk(StateAfterLeftColon::CHUNK));
                    let w = await_try!(w.json_value(this));
                    await_!(w.end_with_right_brace(()))
                }
                Either::Right(this) => {
                    let w = w.start_to_consume_chunks_of_non_empty_object(());
                    let w =
                        await_try!(w.consume_contentful_first_chunk(StateAfterRightColon::CHUNK));
                    let w = await_try!(w.json_value(this));
                    await_!(w.end_with_right_brace(()))
                }
            }
        }
    });
    const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
}

impl<A: ToJson, B: ToJson> ToJson for Either<A, B> {
    type ToJsonKind = json_kinds::Object;
    json_fns!({
        json_provide_to::json_provide_to_try::json_provide_to_async_try::ToJsonKind;
        use trait_mod;
        async |&self, w| {
            use trait_mod::{
                CONSUME_JSON_CHUNKS as _, CONSUME_JSON_CHUNKS_FROM_INIT as _, await_, await_try,
            };
            match self {
                Either::Left(this) => {
                    let w = w.start_to_consume_chunks_of_non_empty_object(());
                    let w =
                        await_try!(w.consume_contentful_first_chunk(StateAfterLeftColon::CHUNK));
                    let w = await_try!(w.json_value(this));
                    await_!(w.end_with_right_brace(()))
                }
                Either::Right(this) => {
                    let w = w.start_to_consume_chunks_of_non_empty_object(());
                    let w =
                        await_try!(w.consume_contentful_first_chunk(StateAfterRightColon::CHUNK));
                    let w = await_try!(w.json_value(this));
                    await_!(w.end_with_right_brace(()))
                }
            }
        }
    });

    const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
}
