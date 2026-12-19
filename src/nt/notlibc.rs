use core::ffi::{c_int, c_void};


#[unsafe(no_mangle)]
unsafe extern "C" fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    let mut dest_u8 = dest as *mut u8;
    let mut src_u8 = src as *const u8;
    for _ in 0..n {
        unsafe { *dest_u8 = *src_u8 };
        dest_u8 = dest_u8.wrapping_add(1);
        src_u8 = src_u8.wrapping_add(1);
    }
    dest
}

#[unsafe(no_mangle)]
unsafe extern "C" fn memset(dest: *mut c_void, byte: c_int, n: usize) -> *mut c_void {
    let mut dest_u8 = dest as *mut u8;
    let byte_u8 = byte as u8;
    for _ in 0..n {
        unsafe { *dest_u8 = byte_u8 };
        dest_u8 = dest_u8.wrapping_add(1);
    }
    dest
}

#[unsafe(no_mangle)]
unsafe extern "C" fn memcmp(s1: *const c_void, s2: *const c_void, n: usize) -> c_int {
    let s1_u8 = s1 as *const u8;
    let s2_u8 = s2 as *const u8;
    for _ in 0..n {
        let c1 = unsafe { *s1_u8 };
        let c2 = unsafe { *s2_u8 };
        let i1 = c1 as c_int;
        let i2 = c2 as c_int;
        let diff = i1 - i2;
        if diff != 0 {
            return diff;
        }
    }
    0
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rust_eh_personality() {
    // crash me
    crate::nt::exit(crate::nt::NTSTATUS(1));
}
