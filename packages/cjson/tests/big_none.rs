type BigType = [u8; 1024 * 1024];

#[cfg_attr(__cjson_test_stack_overflow, test)]
fn big_none_stack_overflow() {
    let json = ::cjson::json_to_string!((None) as Option<BigType>);
    assert_eq!(json, "null");
}

#[test]
fn ref_big_none() {
    let json = ::cjson::json_to_string!((&None) as &Option<BigType>);
    assert_eq!(json, "null");
}