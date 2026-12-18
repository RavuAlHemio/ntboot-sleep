mod c_interface;


use crate::nt::c_interface::{HANDLE, NtClose, NtCurrentProcess, NtTerminateProcess};
pub use crate::nt::c_interface::NTSTATUS;


pub struct Process {
    handle: HANDLE,
}
impl Process {
    pub const fn current() -> Self {
        Self {
            handle: NtCurrentProcess(),
        }
    }

    pub const fn from_handle(handle: HANDLE) -> Self {
        Self {
            handle,
        }
    }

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


// pass this marker function via the C ABI;
// this allows us to mark functions as no-return
// (because a previous operation terminated us)
// even though there is no way to implement one in Rust

#[export_name = "no_return_marker"]
fn no_return_marker_impl() -> NTSTATUS {
    NTSTATUS(1)
}

unsafe extern "C" {
    safe fn no_return_marker() -> !;
}


pub fn exit(status: NTSTATUS) -> ! {
    let process = Process::current();
    process.terminate(status);
    no_return_marker();
}
