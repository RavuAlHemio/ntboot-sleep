#![no_main]
#![no_std]


mod nt;
mod stackstring;


use core::ffi::c_void;
use core::panic::PanicInfo;

use crate::nt::{NTSTATUS, exit};


#[panic_handler]
fn panic_abort(panic_info: &PanicInfo<'_>) -> ! {
    let _ = panic_info;
    exit(NTSTATUS(1));
}


#[unsafe(export_name = "NtProcessStartup")]
extern "C" fn nt_process_startup(peb: *mut c_void) -> ! {
    let _ = peb;
    crate::stackstring::print("hi!\r\n");
    exit(NTSTATUS(0));
}
