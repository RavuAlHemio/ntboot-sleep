use core::ffi::c_void;

use crate::nt::{NTSTATUS, WCHAR};


struct StackStringHolder {
    ptr: *const u8,
    length: usize,
}


#[unsafe(no_mangle)]
extern "C" fn stackstring_wchar_count(s: *const c_void) -> usize {
    let ssh = unsafe { &*(s as *const StackStringHolder) };
    let ssh_slice = unsafe { core::slice::from_raw_parts(ssh.ptr, ssh.length) };
    // SAFETY: the data in ssh always starts out as as &str
    let ssh_str = unsafe { core::str::from_utf8_unchecked(ssh_slice) };
    ssh_str.encode_utf16().count()
}

#[unsafe(no_mangle)]
extern "C" fn stackstring_wchar_encode(s: *const c_void, buf: *mut WCHAR) {
    let ssh = unsafe { &*(s as *const StackStringHolder) };
    let ssh_slice = unsafe { core::slice::from_raw_parts(ssh.ptr, ssh.length) };
    // SAFETY: the data in ssh always starts out as as &str
    let ssh_str = unsafe { core::str::from_utf8_unchecked(ssh_slice) };

    let buf_len = ssh_str.encode_utf16().count();
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, buf_len) };
    for (buf_elem, word) in buf_slice.iter_mut().zip(ssh_str.encode_utf16()) {
        *buf_elem = word;
    }
}

unsafe extern "C" {
    fn stackstring_print(s: *const c_void) -> NTSTATUS;
}

pub fn print(string: &str) -> NTSTATUS {
    let ssh = StackStringHolder {
        ptr: string.as_bytes().as_ptr(),
        length: string.len(),
    };
    let ssh_ptr = &raw const ssh;
    unsafe { stackstring_print(ssh_ptr as *const c_void) }
}
