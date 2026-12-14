macro_rules! impl_for_const_state {
    ($Ty:ty, tokens $tokens:tt) => {
        impl crate::r#const::HasConstState for $Ty {
            const STATE: crate::r#const::State = crate::__private_json_concat_compile_time_tokens_state! {
                (crate::r#const::State::INIT) $tokens
            };
        }
        impl $Ty {
            const CHUNK:crate::r#const::ContentfulFirstChunkOfObjectAsStr<'_, $Ty>=const {
                    crate::__private::write::NonEmptyObject::ContentfulFirstChunkAsArray::<{
                        crate::__private_json_concat_compile_time_tokens_len!{
                            $tokens
                        }
                    },$Ty, >::from_array_vec({
                        let mut buf = crate::r#const::StatedChunkBuf::new(crate::r#const::State::INIT);
                        crate::__private_json_concat_compile_time_tokens_buf!{
                            buf $tokens
                        }
                        buf
                    })
                }.as_str();
        }
    };
    ($Ty:ty, key $paren_key:tt) => {
        crate::utils::const_state::impl_for_const_state! {
            $Ty,
            tokens
            [
                left_brace()double_quote()
                json_string_fragment $paren_key
                double_quote()colon()
            ]
        }
    };
}

pub(crate) use impl_for_const_state;
