//! Refactored from https://docs.rs/serde_json/1.0.151/src/serde_json/ser.rs.html#2079-2133

use core::hint;

use crate::{
    ser::traits::{AsyncTryConsumeTextChunk, ConsumeTextChunk, TryConsumeTextChunk},
    utils::impl_many,
};

use super::define_traits;

pub(crate) struct EscapeStr<'a, W: ?Sized + ConsumeTextChunk>(pub &'a mut W);
pub(crate) struct TryEscapeStr<'a, W: ?Sized + TryConsumeTextChunk>(pub &'a mut W);
pub(crate) struct AsyncTryEscapeStr<'a, W: ?Sized + AsyncTryConsumeTextChunk>(pub &'a mut W);

macro_rules! define_async_fn {
    (
        $(#$attr:tt)*
        $(pub$(($($pub_content:tt)+))?)?
        async
        $($t:tt)*
    ) => {
        $(#$attr)*
        $(pub$(($($pub_content)+))?)?
        $($t)*
    };
}

impl_many!({
    {
        {
            use EscapeStr as ESCAPE_STR;
            use define_traits::base as trait_mod;
        }
        {
            use TryEscapeStr as ESCAPE_STR;
            use define_traits::try_ as trait_mod;
        }
        {
            use AsyncTryEscapeStr as ESCAPE_STR;
            use define_traits::async_try as trait_mod;
            macro_rules! define_async_fn {
                [$($t:tt)*] => [$($t)*];
            }
        }
    }

    use trait_mod::{
        AwaitedOutput, CONSUME_TEXT_CHUNK, XHelpers as _, await_, await_try as tri, last_expr,
    };

    impl<'a, W: ?Sized + CONSUME_TEXT_CHUNK> ESCAPE_STR<'a, W> {
        define_async_fn!(
            pub(crate) async fn format_escaped_str_contents(
                mut self,
                value: &str,
            ) -> AwaitedOutput![(), W] {
                let mut bytes = value.as_bytes();

                let mut i = 0;
                while i < bytes.len() {
                    let (string_run, rest) = bytes.split_at(i);
                    let (&byte, rest) = rest.split_first().unwrap();

                    let escape = ESCAPE[byte as usize];

                    i += 1;
                    if escape == 0 {
                        continue;
                    }

                    bytes = rest;
                    i = 0;

                    // Safety: string_run is a valid utf8 string, since we only split on ascii sequences
                    let string_run = unsafe { str::from_utf8_unchecked(string_run) };
                    if !string_run.is_empty() {
                        tri!(self.0.x_consume_text_chunk(string_run));
                    }

                    let char_escape = match escape {
                        self::BB => CharEscape::Backspace,
                        self::TT => CharEscape::Tab,
                        self::NN => CharEscape::LineFeed,
                        self::FF => CharEscape::FormFeed,
                        self::RR => CharEscape::CarriageReturn,
                        self::QU => CharEscape::Quote,
                        self::BS => CharEscape::ReverseSolidus,
                        self::UU => CharEscape::AsciiControl(byte),
                        // Safety: the escape table does not contain any other type of character.
                        _ => unsafe { hint::unreachable_unchecked() },
                    };
                    tri!(self.write_char_escape(char_escape));
                }

                // Safety: bytes is a valid utf8 string, since we only split on ascii sequences
                let string_run = unsafe { str::from_utf8_unchecked(bytes) };
                if string_run.is_empty() {
                    return last_expr!(());
                }

                await_!(self.0.x_consume_text_chunk(string_run))
            }
        );

        define_async_fn!(
            // Refactored from https://docs.rs/serde_json/1.0.151/src/serde_json/ser.rs.html#1764-1799
            /// Writes a character escape code to the specified writer.
            #[inline]
            async fn write_char_escape(
                &mut self,
                char_escape: CharEscape,
            ) -> AwaitedOutput![(), W] {
                use self::CharEscape::*;

                let escape_char = match char_escape {
                    Quote => b'"',
                    ReverseSolidus => b'\\',
                    Solidus => b'/',
                    Backspace => b'b',
                    FormFeed => b'f',
                    LineFeed => b'n',
                    CarriageReturn => b'r',
                    Tab => b't',
                    AsciiControl(_) => b'u',
                };

                match char_escape {
                    AsciiControl(byte) => {
                        static HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";
                        let bytes = &[
                            b'\\',
                            escape_char,
                            b'0',
                            b'0',
                            HEX_DIGITS[(byte >> 4) as usize],
                            HEX_DIGITS[(byte & 0xF) as usize],
                        ];
                        // Safety: just ascii
                        let s = unsafe { str::from_utf8_unchecked(bytes) };
                        await_!(self.0.x_consume_text_chunk(s))
                    }
                    _ => {
                        let bytes = &[b'\\', escape_char];
                        // Safety: just ascii
                        let s = unsafe { str::from_utf8_unchecked(bytes) };
                        await_!(self.0.x_consume_text_chunk(s))
                    }
                }
            }
        );
    }
});

// Copied from https://docs.rs/serde_json/1.0.151/src/serde_json/ser.rs.html#1516-1537
/// Represents a character escape code in a type-safe manner.
pub enum CharEscape {
    /// An escaped quote `"`
    Quote,
    /// An escaped reverse solidus `\`
    ReverseSolidus,
    /// An escaped solidus `/`
    #[allow(unused)]
    Solidus,
    /// An escaped backspace character (usually escaped as `\b`)
    Backspace,
    /// An escaped form feed character (usually escaped as `\f`)
    FormFeed,
    /// An escaped line feed character (usually escaped as `\n`)
    LineFeed,
    /// An escaped carriage return character (usually escaped as `\r`)
    CarriageReturn,
    /// An escaped tab character (usually escaped as `\t`)
    Tab,
    /// An escaped ASCII plane control character (usually escaped as
    /// `\u00XX` where `XX` are two hex characters)
    AsciiControl(u8),
}

// Copied from https://docs.rs/serde_json/1.0.151/src/serde_json/ser.rs.html#2135-2165
const BB: u8 = b'b'; // \x08
const TT: u8 = b't'; // \x09
const NN: u8 = b'n'; // \x0A
const FF: u8 = b'f'; // \x0C
const RR: u8 = b'r'; // \x0D
const QU: u8 = b'"'; // \x22
const BS: u8 = b'\\'; // \x5C
const UU: u8 = b'u'; // \x00...\x1F except the ones above
const __: u8 = 0;

// Lookup table of escape sequences. A value of b'x' at index i means that byte
// i is escaped as "\x" in JSON. A value of 0 means that byte i is not escaped.
static ESCAPE: [u8; 256] = [
    //   1   2   3   4   5   6   7   8   9   A   B   C   D   E   F
    UU, UU, UU, UU, UU, UU, UU, UU, BB, TT, NN, UU, FF, RR, UU, UU, // 0
    UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, UU, // 1
    __, __, QU, __, __, __, __, __, __, __, __, __, __, __, __, __, // 2
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // 3
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // 4
    __, __, __, __, __, __, __, __, __, __, __, __, BS, __, __, __, // 5
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // 6
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // 7
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // 8
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // 9
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // A
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // B
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // C
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // D
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // E
    __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, __, // F
];
