use cjson::ser::IntoJsonExt as _;

#[test]
fn non_finite() {
    assert_eq!(f32::NAN.into_json_as_string(), "null");
    assert_eq!(f64::NAN.into_json_as_string(), "null");

    assert_eq!(f32::INFINITY.into_json_as_string(), "null");
    assert_eq!(f64::INFINITY.into_json_as_string(), "null");

    assert_eq!(f32::NEG_INFINITY.into_json_as_string(), "null");
    assert_eq!(f64::NEG_INFINITY.into_json_as_string(), "null");
}

#[test]
fn finite() {
    assert_eq!(0f32.into_json_as_string(), "0.0");
    assert_eq!(0f64.into_json_as_string(), "0.0");

    assert_eq!(1f32.into_json_as_string(), "1.0");
    assert_eq!(1f64.into_json_as_string(), "1.0");

    assert_eq!((-1f32).into_json_as_string(), "-1.0");
    assert_eq!((-1f64).into_json_as_string(), "-1.0");
}
