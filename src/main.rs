#![no_main]
#![no_std]


extern crate alloca;
extern crate windows_strings;


mod nt;


use core::ffi::c_void;
use core::panic::PanicInfo;
use core::time::Duration;

use crate::nt::{NTSTATUS, exit, set_up_nt_draw_text};


#[panic_handler]
fn panic_abort(panic_info: &PanicInfo<'_>) -> ! {
    let _ = panic_info;
    exit(NTSTATUS(1));
}


#[unsafe(export_name = "NtProcessStartup")]
extern "C" fn nt_process_startup(peb: *mut c_void) -> ! {
    let _ = peb;

    set_up_nt_draw_text();

    crate::nt::println_str("hi!");
    crate::nt::hard_sleep(Duration::from_secs(42));
    crate::nt::println_str("that's it!");
    exit(NTSTATUS(0));
}
