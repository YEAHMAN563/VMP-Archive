#![allow(dead_code)]

use std::os::raw::{c_char, c_void};
use std::ptr;
use bitflags::bitflags;

#[cfg_attr(
    target_os = "macos",
    link(name = "VMProtectSDK")
)]
#[cfg_attr(
    all(not(target_os = "macos"), target_pointer_width = "64"),
    link(name = "VMProtectSDK64")
)]
#[cfg_attr(
    all(not(target_os = "macos"), target_pointer_width = "32"),
    link(name = "VMProtectSDK32")
)]

unsafe extern "system" {
    // protection of whole function (requires debug symbols/MAP/PDB)
    pub fn VMProtectFunction();
    pub fn VMProtectFunctionVirtualization();
    pub fn VMProtectFunctionMutation();
    pub fn VMProtectFunctionUltra();
    pub fn VMProtectFunctionVirtualizationLockByKey();
    pub fn VMProtectFunctionUltraLockByKey();

    // protection of function part
    pub fn VMProtectBegin(name: *const c_char);
    pub fn VMProtectBeginVirtualization(name: *const c_char);
    pub fn VMProtectBeginMutation(name: *const c_char);
    pub fn VMProtectBeginUltra(name: *const c_char);
    pub fn VMProtectBeginVirtualizationLockByKey(name: *const c_char);
    pub fn VMProtectBeginUltraLockByKey(name: *const c_char);
    pub fn VMProtectEnd();

    // utils
    pub fn VMProtectIsProtected() -> u8;
    pub fn VMProtectIsDebuggerPresent(kernel: u8) -> u8;
    pub fn VMProtectIsVirtualMachinePresent() -> u8;
    pub fn VMProtectIsValidImageCRC() -> u8;
    pub fn VMProtectDecryptStringA(value: *const c_char) -> *const c_char;
    pub fn VMProtectDecryptStringW(value: *const u16) -> *const u16;
    pub fn VMProtectFreeString(value: *const c_void) -> u8;

    // licensing
    pub fn VMProtectSetSerialNumber(serial: *const c_char) -> u32;
    pub fn VMProtectGetSerialNumberState() -> u32;
    pub fn VMProtectGetSerialNumberData(data: *mut VMProtectSerialNumberData, size: u32) -> u8;
    pub fn VMProtectGetCurrentHWID(hwid: *mut c_char, size: u32) -> u32;
    pub fn VMProtectGetOfflineActivationString(code: *const c_char, buf: *mut c_char, size: u32) -> u32;
    pub fn VMProtectGetOfflineDeactivationString(serial: *const c_char, buf: *mut c_char, size: u32) -> u32;

    // activation
    pub fn VMProtectActivateLicense(code: *const c_char, serial: *mut c_char, size: u32) -> u32;
    pub fn VMProtectDeactivateLicense(serial: *const c_char) -> u32;
}

#[derive(Default, Clone, Copy)]
#[repr(C, packed(1))]
pub struct VMProtectDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

#[derive(Clone, Copy)]
#[repr(C, packed(1))]
pub struct VMProtectSerialNumberData {
    pub state: u32,
    pub user_name: [u16; 256],
    pub email: [u16; 256],
    pub expire: VMProtectDate,
    pub max_build: VMProtectDate,
    pub running_time: u32,
    pub user_data_length: u8,
    pub user_data: [u8; 255],
}

impl Default for VMProtectSerialNumberData {
    fn default() -> Self {
        VMProtectSerialNumberData {
            state: 0,
            user_name: [0; 256],
            email: [0; 256],
            expire: VMProtectDate::default(),
            max_build: VMProtectDate::default(),
            running_time: 0,
            user_data_length: 0,
            user_data: [0; 255],
        }
    }
}

#[inline(always)]
pub fn function() {
    unsafe { VMProtectFunction() };
}

#[inline(always)]
pub fn function_mutation() {
    unsafe { VMProtectFunctionMutation() };
}

#[inline(always)]
pub fn function_virtualization() {
    unsafe { VMProtectFunctionVirtualization() };
}

#[inline(always)]
pub fn function_virtualization_lock_by_key() {
    unsafe { VMProtectFunctionVirtualizationLockByKey() };
}

#[inline(always)]
pub fn function_ultra() {
    unsafe { VMProtectFunctionUltra() };
}

#[inline(always)]
pub fn function_ultra_lock_by_key() {
    unsafe { VMProtectFunctionUltraLockByKey() };
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[inline(always)]
pub fn begin(str: *const c_char) {
    unsafe { VMProtectBegin(str) };
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[inline(always)]
pub fn begin_mutation(str: *const c_char) {
    unsafe { VMProtectBeginMutation(str) };
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[inline(always)]
pub fn begin_virtualization(str: *const c_char) {
    unsafe { VMProtectBeginVirtualization(str) };
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[inline(always)]
pub fn begin_virtualization_lock_by_key(str: *const c_char) {
    unsafe { VMProtectBeginVirtualizationLockByKey(str) };
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[inline(always)]
pub fn begin_ultra(str: *const c_char) {
    unsafe { VMProtectBeginUltra(str) };
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[inline(always)]
pub fn begin_ultra_lock_by_key(str: *const c_char) {
    unsafe { VMProtectBeginUltraLockByKey(str) };
}

#[inline(always)]
pub fn end() {
    unsafe { VMProtectEnd() };
}

#[inline(always)]
pub fn is_protected() -> bool {
    unsafe { VMProtectIsProtected() == 1 }
}

#[inline(always)]
pub fn is_debugger_present(check_kernel_mode: bool) -> bool {
    unsafe { VMProtectIsDebuggerPresent(if check_kernel_mode { 1 } else { 0 }) == 1 }
}

#[inline(always)]
pub fn is_virtual_machine_present() -> bool {
    unsafe { VMProtectIsVirtualMachinePresent() == 1 }
}

#[inline(always)]
pub fn is_valid_image_crc() -> bool {
    unsafe { VMProtectIsValidImageCRC() == 1 }
}

#[inline(always)]
pub fn get_current_hwid() -> String {
    let size = unsafe { VMProtectGetCurrentHWID(ptr::null_mut(), 0) };
    let mut buf: Vec<u8> = Vec::with_capacity(size as usize);
    unsafe { VMProtectGetCurrentHWID(buf.as_mut_ptr() as *mut c_char, size) };
    unsafe { buf.set_len(size as usize - 1) };
    unsafe { String::from_utf8_unchecked(buf) }
}

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct SerialState: u32 {
        const CORRUPTED = 0x00000001;
        const INVALID = 0x00000002;
        const BLACKLISTED = 0x00000004;
        const DATE_EXPIRED = 0x00000008;
        const RUNNING_TIME_OVER = 0x00000010;
        const BAD_HWID = 0x00000020;
        const MAX_BUILD_EXPIRED = 0x00000040;
    }
}
impl SerialState {
    pub fn new(value: u32) -> Option<Self> {
        SerialState::from_bits(value)
    }
    #[inline(always)]
    pub fn is_success(&self) -> bool {
        self.is_empty()
    }
    #[inline(always)]
    pub fn is_corrupted(&self) -> bool {
        self.contains(SerialState::CORRUPTED)
    }
    #[inline]
    pub fn is_invalid(&self) -> bool {
        self.contains(Self::INVALID)
    }
    #[inline(always)]
    pub fn is_blacklisted(&self) -> bool {
        self.contains(SerialState::BLACKLISTED)
    }
    #[inline(always)]
    pub fn is_date_expired(&self) -> bool {
        self.contains(SerialState::DATE_EXPIRED)
    }
    #[inline(always)]
    pub fn is_running_time_over(&self) -> bool {
        self.contains(SerialState::RUNNING_TIME_OVER)
    }
    #[inline(always)]
    pub fn is_bad_hwid(&self) -> bool {
        self.contains(SerialState::BAD_HWID)
    }
    #[inline(always)]
    pub fn is_max_build_expired(&self) -> bool {
        self.contains(SerialState::MAX_BUILD_EXPIRED)
    }
}

#[inline(always)]
pub fn set_serial_number(serial: &str) -> SerialState {
    let result = if serial.is_empty() {
        unsafe {
            VMProtectSetSerialNumber(ptr::null())
        }
    } else {
        let mut buf = serial.as_bytes().to_vec();
        buf.push(0);

        unsafe {
            VMProtectSetSerialNumber(buf.as_ptr() as *const c_char)
        }
    };

    SerialState::new(result).unwrap_or(SerialState::INVALID)
}

#[inline(always)]
pub fn get_serial_number_state() -> SerialState {
    SerialState::new(unsafe { VMProtectGetSerialNumberState() }).unwrap_or(SerialState::INVALID)
}