#![no_main]
#![no_std]


extern crate alloca;
extern crate windows_strings;


mod nt;


use core::ffi::c_void;
use core::panic::PanicInfo;
use core::time::Duration;

use crate::nt::{NTSTATUS, exit, set_up_nt_draw_text};


#[macro_export]
macro_rules! dbg_print {
    ($format_str:literal $(, $format_arg:expr)* $(,)?) => {
        unsafe {
            crate::nt::DbgPrintEx(
                crate::nt::DPFLTR_AUTOCHK_ID,
                crate::nt::DPFLTR_INFO_LEVEL,
                ::windows_strings::PCSTR::from_raw(
                    concat!("ntboot-sleep: ", $format_str, "\r\n\0").as_ptr() as *const ::core::ffi::c_char
                )
                $(, $format_arg)*
            )
        }
    };
}


#[panic_handler]
fn panic_abort(panic_info: &PanicInfo<'_>) -> ! {
    let _ = panic_info;
    dbg_print!("oh no, we exploded");
    exit(NTSTATUS(1));
}


#[unsafe(export_name = "NtProcessStartup")]
extern "C" fn nt_process_startup(peb: *mut c_void) -> ! {
    let _ = peb;

    dbg_print!("setting up NtDrawText");
    set_up_nt_draw_text();
    dbg_print!("set up NtDrawText");

    crate::nt::println_str("hi!");
    crate::nt::hard_sleep(Duration::from_secs(42));
    crate::nt::println_str("that's it!");
    exit(NTSTATUS(0));
}
