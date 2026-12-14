use ::cjson::values::ChainObject;
use ::cjson::values::ObjectOfIter;
use ::either::Either;
use cjson::values::Never;

macro_rules! assert_json_eq {
    ($v:expr, $eq:expr) => {
        // TODO: test async try
        assert_eq!(
            ::cjson::ser::IntoJsonExt::into_json_as_string($v.clone()),
            $eq
        );
        assert_eq!(
            ::cjson::ser::IntoJsonExt::into_json_as_try::<::cjson::ser::IoWrite<Vec<u8>>>($v)
                .unwrap()
                .0,
            $eq.as_bytes()
        );
    };
}

#[test]
fn chain_object_of_iter_with_another() {
    let value: ChainObject<ObjectOfIter<[(&str, u8); 1]>, Either<Never, u8>> =
        ChainObject(ObjectOfIter([("0", 0)]), Either::Right(1));
    assert_json_eq!(value, r#"{"0":0,"Right":1}"#);
}
