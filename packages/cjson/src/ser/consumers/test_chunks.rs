use alloc::string::String;

use crate::{
    r#const::states,
    ser::{
        ConsumeJsonChunks as _, ConsumeJsonText, consumers::open_close::OpenClose,
        traits::ConsumeTextChunk,
    },
    utils::const_state::impl_for_const_state,
};

use super::{ConsumeChunksOfNonEmptyObject, ConsumeJsonChunksFromInit as _};

enum StateAfterRightColon {}

impl_for_const_state!(StateAfterRightColon, key("my key"));

#[test]
fn object_with_1_key() {
    let mut s = String::new();
    let w = ConsumeChunksOfNonEmptyObject::<
        _,
        ConsumeJsonText<_>,
        states::Init,
        { OpenClose::PREPEND_COMMA_CLOSE_GROUP.as_u8() },
    >(s.as_mut_consume_text_chunk(), core::marker::PhantomData);
    let w = w.consume_contentful_first_chunk(StateAfterRightColon::CHUNK);
    let w = w.json_value(1);
    w.end_with_right_brace(());

    assert_eq!(s, ",\"my key\":1}");
}
