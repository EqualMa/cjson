use alloc::string::String;

use crate::{
    ser::{ConsumeChained, traits::ConsumeTextChunk},
    values::{EmptyObject, ObjectOfIter},
};

use super::ConsumeChainedObjectsFull;

#[test]
fn test() {
    let mut s = String::new();
    let mut w = ConsumeChainedObjectsFull::new(s.as_mut_consume_text_chunk());

    w.extend(EmptyObject);
    assert!(!w.started);

    w.extend(ObjectOfIter([("a", "b")]));
    assert!(w.started);
}
