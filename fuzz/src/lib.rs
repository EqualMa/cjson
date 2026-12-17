mod simple_enum;
mod utils;

pub mod program;

mod common_traits;

// mod code; // TODO: remove
#[cfg(todo)]
mod codes;
pub mod macros;
mod traits;
mod types;
mod values;

mod generic_type;
mod never_type;
mod value_from_input;

mod default_mutator;

pub mod json_write;

pub mod fuzz_helpers;

#[cfg(test)]
mod tests;
