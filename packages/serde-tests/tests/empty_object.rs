use cjson::values::EmptyObject;

#[test]
fn message_pack() {
    let out = rmp_serde::to_vec(&EmptyObject).unwrap();
    assert_eq!(out, [0x90]); // MessagePack empty array

    let EmptyObject: EmptyObject = rmp_serde::from_slice(&out).unwrap();

    let out = rmp_serde::to_vec_named(&EmptyObject).unwrap();
    assert_eq!(out, [0x80]); // MessagePack empty map
    let EmptyObject: EmptyObject = rmp_serde::from_slice(&out).unwrap();
}

#[test]
fn serde_json() {
    let out = serde_json::to_string(&EmptyObject).unwrap();
    assert_eq!(out, "{}");

    let EmptyObject: EmptyObject = serde_json::from_slice(out.as_bytes()).unwrap();

    let EmptyObject: EmptyObject = serde_json::from_slice(b"{ }").unwrap();

    let err = serde_json::from_slice::<EmptyObject>(br#"{"a":0}"#).unwrap_err();
    eprintln!("expected error: {err}");

    // The followings are allowed
    let EmptyObject: EmptyObject = serde_json::from_slice(b"[]").unwrap();
    let EmptyObject: EmptyObject = serde_json::from_slice(b"[ ]").unwrap();

    let err = serde_json::from_slice::<EmptyObject>(b"[null]").unwrap_err();
    eprintln!("expected error: {err}")
}
