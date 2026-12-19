use std::ffi::c_void;
use std::num::NonZeroU64;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use cadroue_infrastructure::sentinel::contract::{SentinelObservation, SentinelWorldPort};

const SENTINEL_QUERY_ACCESS: u32 = 0x1000;
const SENTINEL_ACTIVE_CODE: u32 = 259;
const SENTINEL_DENIAL_CODE: u32 = 5;

const SENTINEL_SIGNAL_ACCESS: u32 = 0x00100000;
const SENTINEL_TIMEOUT_CODE: u32 = 258;
const SENTINEL_INVALID_CODE: u32 = 87;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(
        sentinel_access: u32,
        sentinel_inherit: i32,
        sentinel_process_id: u32,
    ) -> *mut c_void;
    fn GetExitCodeProcess(sentinel_handle: *mut c_void, sentinel_code: *mut u32) -> i32;
    fn GetProcessTimes(
        sentinel_token: *mut c_void,
        sentinel_creation: *mut [u32; 2],
        sentinel_exit: *mut [u32; 2],
        sentinel_kernel: *mut [u32; 2],
        sentinel_user: *mut [u32; 2],
    ) -> i32;
    fn WaitForSingleObject(sentinel_token: usize, sentinel_duration: u32) -> u32;
    fn K32EnumProcesses(
        sentinel_buffer: *mut u32,
        sentinel_capacity: u32,
        sentinel_size: *mut u32,
    ) -> i32;
    fn GetLastError() -> u32;
}

pub struct SentinelEntrance;

impl SentinelWorldPort for SentinelEntrance {
    fn sentinel_pid_check(&self, sentinel_pid: u32) -> bool {
        let sentinel_token = unsafe { OpenProcess(SENTINEL_QUERY_ACCESS, 0, sentinel_pid) };
        if sentinel_token.is_null() {
            let sentinel_error = unsafe { GetLastError() };
            return sentinel_error == SENTINEL_DENIAL_CODE;
        }
        let sentinel_guard = unsafe { OwnedHandle::from_raw_handle(sentinel_token) };
        let mut sentinel_exit_code = 0u32;
        let sentinel_status =
            unsafe { GetExitCodeProcess(sentinel_guard.as_raw_handle(), &mut sentinel_exit_code) };
        sentinel_status != 0 && sentinel_exit_code == SENTINEL_ACTIVE_CODE
    }

    fn sentinel_current_read(&self) -> Option<u32> {
        let sentinel_pid = std::process::id();
        (sentinel_pid != 0).then_some(sentinel_pid)
    }

    fn sentinel_observation_read(&self, sentinel_pid: u32) -> SentinelObservation {
        let sentinel_token = unsafe {
            OpenProcess(
                SENTINEL_QUERY_ACCESS | SENTINEL_SIGNAL_ACCESS,
                0,
                sentinel_pid,
            )
        };
        if sentinel_token.is_null() {
            return match unsafe { GetLastError() } {
                SENTINEL_INVALID_CODE => Self::sentinel_absence_check(sentinel_pid),
                _ => SentinelObservation::SentinelUncertainty,
            };
        }
        let sentinel_guard = unsafe { OwnedHandle::from_raw_handle(sentinel_token) };
        match unsafe { WaitForSingleObject(sentinel_guard.as_raw_handle() as usize, 0) } {
            0 => SentinelObservation::SentinelAbsence,
            SENTINEL_TIMEOUT_CODE => Self::sentinel_creation_read(&sentinel_guard),
            _ => SentinelObservation::SentinelUncertainty,
        }
    }
}

impl SentinelEntrance {
    fn sentinel_creation_read(sentinel_guard: &OwnedHandle) -> SentinelObservation {
        let mut sentinel_creation = [0; 2];
        let mut sentinel_exit = [0; 2];
        let mut sentinel_kernel = [0; 2];
        let mut sentinel_user = [0; 2];
        let sentinel_status = unsafe {
            GetProcessTimes(
                sentinel_guard.as_raw_handle(),
                &mut sentinel_creation,
                &mut sentinel_exit,
                &mut sentinel_kernel,
                &mut sentinel_user,
            )
        };
        if sentinel_status == 0 {
            return SentinelObservation::SentinelUncertainty;
        }
        let [sentinel_low_word, sentinel_high_word] = sentinel_creation;
        let sentinel_time = u64::from(sentinel_low_word) | (u64::from(sentinel_high_word) << 32);
        match NonZeroU64::new(sentinel_time) {
            Some(sentinel_time) => SentinelObservation::SentinelPresence(sentinel_time),
            None => SentinelObservation::SentinelUncertainty,
        }
    }

    fn sentinel_absence_check(sentinel_pid: u32) -> SentinelObservation {
        let mut sentinel_buffer = vec![0u32; 65536];
        let sentinel_capacity = std::mem::size_of_val(sentinel_buffer.as_slice()) as u32;
        let mut sentinel_size = 0;
        let sentinel_status = unsafe {
            K32EnumProcesses(
                sentinel_buffer.as_mut_ptr(),
                sentinel_capacity,
                &mut sentinel_size,
            )
        };
        let Some(sentinel_list) = sentinel_buffer.get(..(sentinel_size as usize / 4)) else {
            return SentinelObservation::SentinelUncertainty;
        };
        if sentinel_status == 0
            || sentinel_size == 0
            || sentinel_size >= sentinel_capacity
            || sentinel_size % 4 != 0
            || sentinel_list.contains(&sentinel_pid)
        {
            return SentinelObservation::SentinelUncertainty;
        }
        SentinelObservation::SentinelAbsence
    }
}
