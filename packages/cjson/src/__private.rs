pub use str;

/// used by [`crate::impl_to_json!`]
pub use bool;

/// used by [`crate::json_to!`]
pub use Default;

/// used by [`crate::__private_impl_to_json_parsed_as_body!`]
pub use Result;

#[cfg(feature = "alloc")]
/// used by [`crate::json_to!`]
pub use ::alloc::string::String;

pub mod well_known_macro {
    pub use crate::__private_json_well_known_macro_json_string as json_string;
    pub use crate::__private_json_well_known_macro_json_value_generic_const as json_value_generic_const;
}

pub mod state_then_runtime {
    pub use crate::r#const::states::{
        ThenItemsAfterArrayStartBeforeItem as json_items_after_array_start_before_item,
        ThenItemsAfterItem as json_items_after_item,
        ThenItemsBetweenBrackets as json_items_between_brackets,
        ThenKvsAfterFieldValue as json_kvs_after_field_value,
        ThenKvsAfterObjectStartBeforeKv as json_kvs_after_object_start_before_kv,
        ThenKvsBetweenBraces as json_kvs_between_braces,
        ThenStringFragment as json_string_fragment, ThenValue as json_value,
    };
}

pub mod impl_to_json_kinds {
    pub mod full {
        pub use crate::ser::json_kinds::{
            //
            AnyValue as json_value_generic_const,
            Array as EmptyArray,
            Array as ArrayOfItems,
            Object as EmptyObject,
            Object as ObjectOfKvs,
        };
    }
    pub mod chunks {
        pub use crate::ser::json_kinds::{
            //
            Array as NonEmptyArray,
            JsonString as json_string,
            Object as NonEmptyObject,
        };
    }
}

// TODO: rename to write
pub mod only_compile_time;
pub use only_compile_time as write;

pub mod refed;

#[cfg(feature = "proc-macro")]
pub mod proc_macro {
    pub use ::core::{compile_error, primitive::str, stringify};
}

pub mod macro_used_names;
