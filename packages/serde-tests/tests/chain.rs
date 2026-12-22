use cjson::values::{ChainObject, EmptyObject};
use serde::Serialize;

#[test]
fn chain_object() {
    #[derive(Serialize)]
    struct MyObj {
        my: u128,
    }

    let my = u128::MAX;
    let obj = MyObj { my };
    let val = ChainObject(obj, EmptyObject);

    let json = serde_json::to_string(&val).unwrap();

    let expected = format!(r#"{{"my":{}}}"#, my);
    assert_eq!(json, expected);
}

#[test]
fn chain_object_u128_in_enum_variant() {
    #[derive(Serialize)]
    enum MyObj {
        MyObj { my: u128 },
    }

    let my = u128::MAX;
    let obj = MyObj::MyObj { my };

    let val = ChainObject(obj, EmptyObject);

    let e = serde_json::to_string(&val).unwrap_err();

    assert_eq!(e.to_string(), "u128 is not supported");
}
