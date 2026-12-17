use crate::macros::JsonWriteSource;

#[test]
fn borsh_empty_slice() {
    let _err = ::borsh::from_slice::<JsonWriteSource>(&[]).unwrap_err();
}
