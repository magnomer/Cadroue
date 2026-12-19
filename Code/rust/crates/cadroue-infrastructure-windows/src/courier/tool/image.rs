use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::process::Child;

use cadroue_infrastructure::courier::contract::CourierFingerprint;

use super::courier_status_check;

const COURIER_DRIVE_FLAG: u32 = 0;
const COURIER_VOLUME_FLAG: u32 = 1;
const COURIER_NATIVE_FLAG: u32 = 2;
const COURIER_IMAGE_FLAG: u32 = 1;
const COURIER_FINGERPRINT_CLASS: i32 = 18;
const COURIER_VOLUME_PREFIX: &str = r"\\?\Volume{";
const COURIER_VOLUME_FORMATS: [&str; 2] = ["NTFS", "ReFS"];

#[repr(C)]
struct CourierFileFingerprint {
    courier_file_volume: u64,
    courier_file_fingerprint: [u8; 16],
}

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn GetVolumeInformationByHandleW(
        file: *mut c_void,
        name: *mut u16,
        name_capacity: u32,
        serial: *mut u32,
        component: *mut u32,
        flags: *mut u32,
        format: *mut u16,
        format_capacity: u32,
    ) -> i32;
    fn QueryFullProcessImageNameW(
        process: *mut c_void,
        flags: u32,
        buffer: *mut u16,
        capacity: *mut u32,
    ) -> i32;
    fn GetFileInformationByHandleEx(
        file: *mut c_void,
        class: i32,
        information: *mut core::ffi::c_void,
        size: u32,
    ) -> i32;
    fn GetFinalPathNameByHandleW(
        file: *mut c_void,
        buffer: *mut u16,
        capacity: u32,
        flags: u32,
    ) -> u32;
}

pub(super) fn courier_volume_check(courier_file: &File) -> io::Result<()> {
    let mut courier_buffer = [0u16; 64];
    courier_status_check(unsafe {
        GetVolumeInformationByHandleW(
            courier_file.as_raw_handle(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            courier_buffer.as_mut_ptr(),
            courier_buffer.len() as u32,
        )
    })?;
    let courier_system = courier_buffer
        .split(|courier_unit| *courier_unit == 0)
        .next()
        .map(String::from_utf16_lossy)
        .unwrap_or_default();
    if !COURIER_VOLUME_FORMATS.contains(&courier_system.as_str()) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("the executable's file system {courier_system} is not NTFS or ReFS"),
        ));
    }
    Ok(())
}

pub(super) fn courier_child_read(courier_child: &Child) -> io::Result<String> {
    let mut courier_buffer = vec![0u16; 32_768];
    let mut courier_length = courier_buffer.len() as u32;
    courier_status_check(unsafe {
        QueryFullProcessImageNameW(
            courier_child.as_raw_handle(),
            COURIER_IMAGE_FLAG,
            courier_buffer.as_mut_ptr(),
            &mut courier_length,
        )
    })?;
    courier_buffer
        .get(..courier_length as usize)
        .and_then(|courier_units| String::from_utf16(courier_units).ok())
        .ok_or_else(|| io::Error::other("the started image name is not readable"))
}

fn courier_name_read(courier_file: &File, courier_flags: u32) -> io::Result<Vec<u16>> {
    let mut courier_buffer = vec![0; 32_768];
    let courier_length = unsafe {
        GetFinalPathNameByHandleW(
            courier_file.as_raw_handle(),
            courier_buffer.as_mut_ptr(),
            courier_buffer.len() as u32,
            courier_flags,
        )
    } as usize;
    if courier_length == 0 {
        return Err(io::Error::last_os_error());
    }
    if courier_length > courier_buffer.len() {
        return Err(io::Error::other("the executable name is too long"));
    }
    courier_buffer.truncate(courier_length);
    Ok(courier_buffer)
}

pub(super) fn courier_native_read(courier_file: &File) -> io::Result<String> {
    String::from_utf16(&courier_name_read(courier_file, COURIER_NATIVE_FLAG)?)
        .map_err(|_| io::Error::other("the executable's native name is not readable"))
}

fn courier_path_check(courier_path: &str) -> bool {
    let courier_target = Path::new(courier_path);
    courier_target.is_absolute()
        && courier_target
            .extension()
            .is_some_and(|courier_extension| courier_extension.eq_ignore_ascii_case("exe"))
}

pub(super) fn courier_start_read(courier_file: &File) -> io::Result<String> {
    String::from_utf16(&courier_name_read(courier_file, COURIER_DRIVE_FLAG)?)
        .ok()
        .filter(|courier_path| courier_path_check(courier_path))
        .ok_or_else(|| io::Error::other("the executable has no local drive image path"))
}

pub(super) fn courier_target_read(courier_file: &File) -> io::Result<String> {
    String::from_utf16(&courier_name_read(courier_file, COURIER_VOLUME_FLAG)?)
        .ok()
        .filter(|courier_path| {
            courier_path.starts_with(COURIER_VOLUME_PREFIX)
                && courier_path
                    .split_once("}\\")
                    .is_some_and(|(_, courier_name)| !courier_name.contains(':'))
                && courier_path_check(courier_path)
        })
        .ok_or_else(|| io::Error::other("the executable has no local volume GUID image path"))
}

pub(super) fn courier_fingerprint_read(courier_file: &File) -> io::Result<CourierFingerprint> {
    let mut courier_fingerprint = CourierFileFingerprint {
        courier_file_volume: 0,
        courier_file_fingerprint: [0; 16],
    };
    courier_status_check(unsafe {
        GetFileInformationByHandleEx(
            courier_file.as_raw_handle(),
            COURIER_FINGERPRINT_CLASS,
            (&raw mut courier_fingerprint).cast(),
            size_of::<CourierFileFingerprint>() as u32,
        )
    })?;
    if courier_fingerprint.courier_file_fingerprint == [0; 16] {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the executable has no supported file identity",
        ));
    }
    Ok(CourierFingerprint {
        courier_fingerprint_volume: courier_fingerprint.courier_file_volume,
        courier_fingerprint_file: courier_fingerprint.courier_file_fingerprint,
    })
}
