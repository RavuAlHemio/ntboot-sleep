#![allow(non_camel_case_types)]
#![allow(non_snake_case)]


use core::ffi::{c_long, c_ulong, c_void};

use windows_strings::{PCANSI_STRING, PCSTR, PCUNICODE_STRING, PCWSTR};


// weak-typed typedefs


pub type LONG = c_long;
pub type PLONG = *mut LONG;
pub type ULONG = c_ulong;
pub type PULONG = *mut ULONG;
pub type ULONG_PTR = usize;
pub type PVOID = *mut c_void;


// struct


// (none yet)


// strong-typed typedefs


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct BOOLEAN(pub u8);
pub const FALSE: BOOLEAN = BOOLEAN(0);
pub const TRUE: BOOLEAN = BOOLEAN(1);
impl From<BOOLEAN> for bool {
    fn from(value: BOOLEAN) -> bool {
        if value == FALSE {
            false
        } else {
            true
        }
    }
}
impl From<bool> for BOOLEAN {
    fn from(value: bool) -> BOOLEAN {
        if value { TRUE } else { FALSE }
    }
}


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct HANDLE(pub *mut c_void);
impl HANDLE {
    pub const fn from_usize(value: usize) -> Self { Self(value as *mut c_void) }
    pub const fn from_isize(value: isize) -> Self { Self(value as *mut c_void) }

    pub fn is_zero(&self) -> bool { self.0 == Self::from_usize(0).0 }
    pub fn is_minus_one(&self) -> bool { self.0 == Self::from_isize(-1).0 }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct NTSTATUS(pub c_long);
impl NTSTATUS {
    pub const fn is_success(&self) -> bool {
        self.0 == 0
    }
}


// imported functions


unsafe extern "system" {
    pub fn DbgPrintEx(component_id: ULONG, level: ULONG, format_string: PCSTR, ...) -> ULONG;
    pub fn LdrGetDllHandle(dll_path: PCWSTR, dll_characteristics: PULONG, dll_name: PCUNICODE_STRING, out_dll_handle: *mut PVOID) -> NTSTATUS;
    pub fn LdrGetProcedureAddress(dll_handle: PVOID, procedure_name: PCANSI_STRING, procedure_number: ULONG, out_procedure_address: *mut PVOID) -> NTSTATUS;
    pub fn NtClose(handle: HANDLE) -> NTSTATUS;
    pub fn NtDelayExecution(alertable: BOOLEAN, delay_interval: i64) -> NTSTATUS;
    pub fn NtDisplayString(unicode_string: PCUNICODE_STRING) -> NTSTATUS;
    pub fn NtQueryPerformanceCounter(value_ptr: *mut u64, frequency_ptr_opt: *mut u64) -> NTSTATUS;
    pub fn NtTerminateProcess(process_handle: HANDLE, exit_status: NTSTATUS) -> NTSTATUS;
}


// constants


pub const DPFLTR_AUTOCHK_ID: ULONG = 43;
pub const DPFLTR_INFO_LEVEL: ULONG = 3;


// macros (mostly as inline const functions)


pub const fn NtCurrentProcess() -> HANDLE {
    HANDLE::from_isize(-1)
}
