mod c_interface;
mod notlibc;
mod stupid_once_lock;


use core::ffi::c_ushort;
use core::ptr::null_mut;
use core::time::Duration;

use alloca::with_alloca_zeroed;
use windows_strings::{PCUNICODE_STRING, PCWSTR, PWSTR, UNICODE_STRING, WCHAR, astr, ustr};

use crate::dbg_print;
use crate::nt::c_interface::{
    HANDLE, LdrGetDllHandle, LdrGetProcedureAddress, NtClose, NtCurrentProcess, NtDelayExecution,
    NtDisplayString, NtQueryPerformanceCounter, NtTerminateProcess,
};
pub use crate::nt::c_interface::{
    DPFLTR_AUTOCHK_ID, DPFLTR_INFO_LEVEL, DbgPrintEx, FALSE, NTSTATUS, PVOID,
};
use crate::nt::stupid_once_lock::StupidOnceLock;


pub static NT_DRAW_TEXT_LOCK: StupidOnceLock<Option<unsafe extern "system" fn(PCUNICODE_STRING) -> NTSTATUS>> = StupidOnceLock::new();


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
        }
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

    unsafe {
        NtDelayExecution(FALSE, neg_i64)
    };
}


#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Instant {
    monoclock_100ns: u64,
}
impl Instant {
    pub fn now() -> Self {
        let mut monoclock_100ns = 0;
        loop {
            let ret = unsafe {
                NtQueryPerformanceCounter(&raw mut monoclock_100ns, null_mut())
            };
            if ret.is_success() {
                break;
            }
        }
        Self {
            monoclock_100ns,
        }
    }

    pub fn elapsed_since(&self, earlier: Instant) -> Duration {
        let self_100ns = self.monoclock_100ns;
        let earlier_100ns = earlier.monoclock_100ns;
        let delta_100ns = self_100ns.wrapping_sub(earlier_100ns);
        let delta_100ns_u128: u128 = delta_100ns.into();
        let delta_ns = delta_100ns_u128 * 100;
        Duration::from_nanos_u128(delta_ns)
    }

    pub fn print_value(&self) {
        print_i128(self.monoclock_100ns.into());
    }
}


pub fn hard_sleep(mut duration: Duration) {
    let mut start = Instant::now();

    loop {
        // eepy
        sleep(duration);

        let i_awake = Instant::now();
        let how_long_i_slept = i_awake.elapsed_since(start);
        if how_long_i_slept >= duration {
            break;
        }

        // we sleep less next time
        start = i_awake;
        duration -= how_long_i_slept;
    }
}

pub fn print_str(text: &str) {
    // calculate UTF-16 length
    let utf16_len_wchars = text.encode_utf16().count();
    let utf16_len_bytes = utf16_len_wchars * core::mem::size_of::<WCHAR>();

    // can we get this down to an ushort?
    let utf16_len_bytes_ushort: c_ushort = utf16_len_bytes.try_into().unwrap();

    // pass through alloca
    with_alloca_zeroed(utf16_len_bytes, |buf| {
        // set up the slice
        let word_slice = unsafe {
            core::slice::from_raw_parts_mut(
                buf.as_mut_ptr() as *mut WCHAR,
                utf16_len_wchars,
            )
        };
        // encode as UTF-16
        for (dst, src) in word_slice.iter_mut().zip(text.encode_utf16()) {
            *dst = src;
        }
        // spit it out
        crate::nt::print_wchars(word_slice);
    });
}

pub fn println_str(text: &str) {
    if let Some(ndt_opt) = NT_DRAW_TEXT_LOCK.get() {
        if ndt_opt.is_some() {
            // output without newline
            print_str(text);
            return;
        }
    }
    print_str(text);
    print_str("\r\n");
}

pub fn print_wchars(wchars: &[WCHAR]) {
    let usize_length_wchars = wchars.len();
    let usize_length_wchars_with_nul = usize_length_wchars + 1;
    let short_length_wchars_with_nul: c_ushort = usize_length_wchars_with_nul
        .try_into().expect("failed to convert length in wchars to ushort");
    let short_length_bytes_with_nul = short_length_wchars_with_nul
        .checked_mul(2).expect("string too long to store byte count in ushort");
    let short_length_bytes = short_length_bytes_with_nul - 2;

    // NtDrawText goes all "invalid argument" on us if we
    // 1. pass constant memory
    // 2. don't NUL-terminate the string
    // 3. don't set `length` to the length without NUL and `maximum_length` to the length with NUL
    // => make a copy of wchars through alloca
    with_alloca_zeroed(short_length_bytes_with_nul.into(), |buf| {
        let buf_ptr = buf.as_mut_ptr();
        let wchar_slice = unsafe {
            core::slice::from_raw_parts_mut(
                buf_ptr as *mut WCHAR,
                usize_length_wchars_with_nul,
            )
        };
        wchar_slice[..usize_length_wchars].copy_from_slice(wchars);
        let unicode_string = UNICODE_STRING {
            length: short_length_bytes,
            maximum_length: short_length_bytes_with_nul,
            buffer: PWSTR::from_raw(wchar_slice.as_mut_ptr() as *mut WCHAR), // NtDisplayString should not modify the buffer
        };

        if let Some(nt_draw_text_opt) = NT_DRAW_TEXT_LOCK.get() {
            if let Some(nt_draw_text) = nt_draw_text_opt {
                dbg_print!("calling NtDrawText");
                let ret = unsafe {
                    nt_draw_text(&raw const unicode_string)
                };
                dbg_print!("NtDrawText returned 0x%08lX", ret.0);
                return;
            }
        }
        dbg_print!("calling NtDisplayString");
        let ret = unsafe {
            NtDisplayString(&raw const unicode_string)
        };
        dbg_print!("NtDisplayString returned 0x%08lX", ret.0);
    });
}

pub fn print_i128(value: i128) {
    // i128::MAX is 2**127-1, which is 39 digits;
    // i128::MIN is -2**127, which is 39 digits and 1 minus sign;
    // each ASCII digit is one WCHAR

    // special-case 0, as it should theoretically have zero digits but it has one
    if value == 0 {
        print_wchars(&[u16::from(b'0')]);
        return;
    }

    // special-case i128::MIN, as we cannot negate it
    if value == -170141183460469231731687303715884105728 {
        print_wchars(&[
            0x002D, 0x0031, 0x0037, 0x0030, 0x0031, 0x0034, 0x0031, 0x0031,
            0x0038, 0x0033, 0x0034, 0x0036, 0x0030, 0x0034, 0x0036, 0x0039,
            0x0032, 0x0033, 0x0031, 0x0037, 0x0033, 0x0031, 0x0036, 0x0038,
            0x0037, 0x0033, 0x0030, 0x0033, 0x0037, 0x0031, 0x0035, 0x0038,
            0x0038, 0x0034, 0x0031, 0x0030, 0x0035, 0x0037, 0x0032, 0x0038,
        ]);
        return;
    }

    let mut words = [0u16; 40];
    let (mut rest_value, start_i) = if value < 0 {
        words[0] = u16::from(b'-');
        (-value, 1)
    } else {
        (value, 0)
    };

    let mut i = start_i;
    while rest_value > 0 {
        debug_assert!(i < words.len());

        let digit = u8::try_from(rest_value % 10).unwrap();
        rest_value /= 10;
        let ascii_digit = b'0' + digit;
        words[i] = u16::from(ascii_digit);
        i += 1;
    }

    let digit_slice = &mut words[start_i..i];
    digit_slice.reverse();

    let wchar_slice = &words[0..i];
    print_wchars(wchar_slice);
}

pub fn try_get_ntdll() -> Option<PVOID> {
    let mut dll_handle = PVOID::default();
    let ntdll = ustr!("ntdll");
    let status = unsafe {
        LdrGetDllHandle(
            PCWSTR::null(),
            null_mut(),
            &raw const ntdll,
            &raw mut dll_handle,
        )
    };
    dbg_print!("LdrGetDllHandle(\"ntdll\") result: 0x%08lX", status.0);
    if status.is_success() {
        Some(dll_handle)
    } else {
        None
    }
}

pub fn try_get_nt_draw_text_pvoid(ntdll_handle: PVOID) -> Option<PVOID> {
    let mut procedure_addr = PVOID::default();
    let procedure_name = astr!("NtDrawText");
    let status = unsafe {
        LdrGetProcedureAddress(
            ntdll_handle,
            &raw const procedure_name,
            0,
            &raw mut procedure_addr,
        )
    };
    dbg_print!("LdrGetProcedureAddress(ntdll, \"NtDrawText\") result: 0x%08lX", status.0);
    if status.is_success() {
        Some(procedure_addr)
    } else {
        None
    }
}

pub fn try_get_nt_draw_text() -> Option<unsafe extern "system" fn(PCUNICODE_STRING) -> NTSTATUS> {
    let ntdll_handle = try_get_ntdll()?;
    let nt_draw_text_pvoid = try_get_nt_draw_text_pvoid(ntdll_handle)?;
    dbg_print!("NtDrawText is at 0x%016zX", nt_draw_text_pvoid as usize);
    let nt_draw_text: Option<unsafe extern "system" fn(PCUNICODE_STRING) -> NTSTATUS> = unsafe { core::mem::transmute(nt_draw_text_pvoid) };
    nt_draw_text
}

pub fn set_up_nt_draw_text() {
    let nt_draw_text = try_get_nt_draw_text();
    NT_DRAW_TEXT_LOCK
        .set(nt_draw_text)
        .expect("NtDrawText already set?!")
}
