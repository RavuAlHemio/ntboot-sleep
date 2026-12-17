#![no_main]
#![no_std]


use core::ffi::{c_long, c_void};
use core::panic::PanicInfo;


#[repr(transparent)]
struct HANDLE(pub *mut c_void);

#[repr(transparent)]
struct NTSTATUS(pub c_long);

#[repr(transparent)]
struct PPEB(pub *mut c_void);


unsafe extern "system" {
    #[link_name = "NtTerminateProcess"]
    safe fn nt_terminate_process(process_handle: HANDLE, exit_status: NTSTATUS) -> !;
}

const fn nt_current_process() -> HANDLE {
    HANDLE(-1 as isize as *mut c_void)
}


#[panic_handler]
fn panic_abort(panic_info: &PanicInfo<'_>) -> ! {
    let _ = panic_info;
    nt_terminate_process(nt_current_process(), NTSTATUS(1));
}


#[unsafe(export_name = "NtProcessStartup")]
extern "C" fn nt_process_startup(peb: PPEB) {
    let _ = peb;
    nt_terminate_process(nt_current_process(), NTSTATUS(0));
}
