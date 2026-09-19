use zmij as ryu;

use crate::{
    ser::{IntoJson, ToJsonByCopyIntoJson, helpers::json_fns, json_kinds, texts},
    utils::impl_many,
};

use super::Finite;

#[cfg(any())]
const SIZE: usize = core::mem::size_of::<ryu::Buffer>();

impl_many!({
    {
        {
            use f64 as Float;
        }
        {
            use f32 as Float;
        }
    }

    impl IntoJson for Finite<Float> {
        type JsonKind = json_kinds::AnyValue;
        json_fns!({
            json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
            use trait_mod;
            async |self, w| {
                use trait_mod::await_;

                let mut buf = ryu::Buffer::new();
                let s = buf.format_finite(self.0);
                await_!(w.consume_any_value(texts::Value::new_without_validation(s), ()))
            }
        });
        const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
    }

    impl IntoJson for Float {
        type JsonKind = json_kinds::AnyValue;
        json_fns!({
            json_provide_into::json_provide_into_try::json_provide_into_async_try::JsonKind;
            use trait_mod;
            async |self, w| {
                use trait_mod::await_;

                let mut buf = ryu::Buffer::new();
                let json = if self.is_finite() {
                    buf.format_finite(self)
                } else {
                    // Same behavior as serde_json and js JSON.stringify
                    "null"
                };
                let json = texts::Value::new_without_validation(json);
                await_!(w.consume_any_value(json, ()))
            }
        });
        const IS_CHAINABLE_AND_ALWAYS_EMPTY: bool = false;
    }

    impl ToJsonByCopyIntoJson for Finite<Float> {}
    impl ToJsonByCopyIntoJson for Float {}
});

mod r#const;
