#![no_main]
#![no_std]
#![allow(non_camel_case_types)]


use core::ffi::{c_char, c_ushort};
use core::ptr::{null, null_mut};


// some base string-related types
pub type CHAR = c_char;
pub type PCHAR = *mut CHAR;
pub type WCHAR = c_ushort;


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct PSTR(*mut CHAR);
impl PSTR {
    pub const fn from_raw(ptr: *mut CHAR) -> Self {
        Self(ptr)
    }

    pub const fn null() -> Self {
        Self(null_mut())
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct PCSTR(*const CHAR);
impl PCSTR {
    pub const fn from_raw(ptr: *const CHAR) -> Self {
        Self(ptr)
    }

    pub const fn null() -> Self {
        Self(null())
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct PWSTR(*mut WCHAR);
impl PWSTR {
    pub const fn from_raw(ptr: *mut WCHAR) -> Self {
        Self(ptr)
    }

    pub const fn null() -> Self {
        Self(null_mut())
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct PCWSTR(*const WCHAR);
impl PCWSTR {
    pub const fn from_raw(ptr: *const WCHAR) -> Self {
        Self(ptr)
    }

    pub const fn null() -> Self {
        Self(null())
    }
}


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(C)]
pub struct UNICODE_STRING {
    /// Number of bytes (not WCHARs!) currently occupied in `buffer`.
    pub length: c_ushort,

    /// Number of bytes (not WCHARS!) currently allocated for `buffer`.
    pub maximum_length: c_ushort,

    pub buffer: PWSTR,
}
pub type PUNICODE_STRING = *mut UNICODE_STRING;
pub type PCUNICODE_STRING = *const UNICODE_STRING;


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(C)]
pub struct ANSI_STRING {
    /// Number of bytes currently occupied in `buffer`.
    pub length: c_ushort,

    /// Number of bytes currently allocated for `buffer`.
    pub maximum_length: c_ushort,

    pub buffer: PSTR,
}
pub type PANSI_STRING = *mut ANSI_STRING;
pub type PCANSI_STRING = *const ANSI_STRING;


include!("windows-rs/crates/libs/strings/src/literals.rs");


#[macro_export]
macro_rules! astr {
    ($s:literal) => {{
        const INPUT: &[u8] = $s.as_bytes();
        const OUTPUT_LEN: usize = INPUT.len();
        if OUTPUT_LEN > (c_ushort::MAX as usize) {
            panic!("string too long for ANSI_STRING");
        }
        const OUTPUT_LEN_USHORT: c_ushort = OUTPUT_LEN as c_ushort;
        const ASTR: $crate::ANSI_STRING = $crate::ANSI_STRING {
            length: OUTPUT_LEN_USHORT,
            maximum_length: OUTPUT_LEN_USHORT,
            buffer: $crate::PSTR::from_raw(INPUT.as_ptr() as *mut $crate::CHAR),
        };
        ASTR
    }};
}

#[macro_export]
macro_rules! ustr {
    ($s:literal) => {{
        const INPUT: &[u8] = $s.as_bytes();
        const OUTPUT_LEN_U16S: usize = $crate::utf16_len(INPUT);
        const OUTPUT_LEN_BYTES: usize = OUTPUT_LEN_U16S * 2;
        if OUTPUT_LEN_BYTES > (c_ushort::MAX as usize) {
            panic!("string too long for UNICODE_STRING");
        }
        const OUTPUT_LEN_BYTES_USHORT: c_ushort = OUTPUT_LEN_BYTES as c_ushort;
        // some Windows procedures require `buffer` to be NUL-terminated,
        // with `length` containing the length (in bytes) without the NUL
        // and `maximum_length` containing the length (in bytes) with it
        const OUTPUT: &[u16; OUTPUT_LEN_U16S + 1] = {
            let mut buffer = [0; OUTPUT_LEN_U16S + 1];
            let mut input_pos = 0;
            let mut output_pos = 0;
            while let Some((mut code_point, new_pos)) = $crate::decode_utf8_char(INPUT, input_pos) {
                input_pos = new_pos;
                if code_point <= 0xffff {
                    buffer[output_pos] = code_point as u16;
                    output_pos += 1;
                } else {
                    code_point -= 0x10000;
                    buffer[output_pos] = 0xd800 + (code_point >> 10) as u16;
                    output_pos += 1;
                    buffer[output_pos] = 0xdc00 + (code_point & 0x3ff) as u16;
                    output_pos += 1;
                }
            }
            &{ buffer }
        };
        const USTR: $crate::UNICODE_STRING = $crate::UNICODE_STRING {
            length: OUTPUT_LEN_BYTES_USHORT,
            maximum_length: OUTPUT_LEN_BYTES_USHORT + 2,
            buffer: $crate::PWSTR::from_raw(OUTPUT.as_ptr() as *mut $crate::WCHAR),
        };
        USTR
    }};
}
