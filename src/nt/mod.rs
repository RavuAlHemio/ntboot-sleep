mod c_interface;
mod notlibc;


use core::time::Duration;

use crate::nt::c_interface::{
    HANDLE, NtClose, NtCurrentProcess, NtDelayExecution, NtTerminateProcess,
};
pub use crate::nt::c_interface::{FALSE, NTSTATUS, WCHAR};


pub struct Process {
    handle: HANDLE,
}
impl Process {
    pub const fn current() -> Self {
        Self {
            handle: NtCurrentProcess(),
        }
    }

    #[allow(unused)]
    pub const fn from_handle(handle: HANDLE) -> Self {
        Self {
            handle,
        }
    }

    #[allow(unused)]
    pub const fn as_handle(&self) -> HANDLE { self.handle }

    pub fn terminate(&self, exit_status: NTSTATUS) -> NTSTATUS {
        unsafe {
            NtTerminateProcess(
                self.handle,
                exit_status,
            )
        };
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        if self.handle.is_zero() || self.handle.is_minus_one() {
            return;
        }
        let _ = unsafe { NtClose(self.handle) };
    }
}


pub fn exit(status: NTSTATUS) -> ! {
    let process = Process::current();
    process.terminate(status);

    // just in case that fails:
    loop {}
}


pub fn sleep(duration: Duration) {
    let nanos = duration.as_nanos();
    let units_100ns = nanos / 100;
    let units_i128: i128 = units_100ns.try_into()
        .unwrap_or(i128::MAX);
    let neg_i128 = -units_i128;
    let neg_i64: i64 = neg_i128.try_into()
        .unwrap_or(i64::MIN);

    // call
    unsafe {
        NtDelayExecution(FALSE, neg_i64)
    };
}
