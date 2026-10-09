macro_rules! assert_json {
    ($eq:expr, $($json:tt)*) => {{
        assert_eq!(::cjson::json_to_string!($($json)*), $eq);
        assert_eq!(
            (|| -> Result<
                ::cjson::ser::IoWrite<Vec<u8>>,
                <::cjson::ser::IoWrite<Vec<u8>> as ::cjson::ser::traits::TryConsumeTextChunk>::Err,
            > {
                Ok(::cjson::json_to_try!($($json)*))
            })().unwrap().0,
            $eq.as_bytes()
        );
    }};
}

#[test]
fn macro_json_string() {
    assert_json!(r#"{"":null}"#, {
        json_string!() = null;
    });
    assert_json!(r#"{"\t":null}"#, {
        json_string!("\x09") = null;
    });

    let key = "a\nb\tc";
    assert_json!(r#"{"a\nb\tc":null}"#, {
        json_string!((key)) = null;
    });
}
