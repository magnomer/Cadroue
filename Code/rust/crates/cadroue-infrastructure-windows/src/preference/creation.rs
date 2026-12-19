use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::ptr::{null, null_mut};

#[repr(C)]
struct PreferenceFolderName {
    preference_length: u16,
    preference_maximum_length: u16,
    preference_buffer: *mut u16,
}

#[repr(C)]
struct PreferenceObjectAttribute {
    preference_length: u32,
    preference_parent_file: *mut c_void,
    preference_folder_name: *mut PreferenceFolderName,
    preference_attribute: u32,
    preference_security_descriptor: *mut c_void,
    preference_security_quality: *mut c_void,
}

#[repr(C)]
#[derive(Default)]
struct PreferenceStatusBlock {
    preference_status: usize,
    preference_information: usize,
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtCreateFile(
        preference_file_pointer: *mut *mut c_void,
        preference_access_mask: u32,
        preference_object_attribute: *const PreferenceObjectAttribute,
        preference_status_block: *mut PreferenceStatusBlock,
        preference_allocation_size: *const i64,
        preference_file_attribute: u32,
        preference_share_flag: u32,
        preference_creation_mode: u32,
        preference_creation_option: u32,
        preference_extra_buffer: *const c_void,
        preference_extra_length: u32,
    ) -> i32;
}

pub(super) fn preference_folder_create(
    preference_parent_file: &File,
    preference_file_name: &str,
) -> io::Result<Option<File>> {
    let mut preference_name_buffer: Vec<u16> = preference_file_name.encode_utf16().collect();
    let preference_length =
        u16::try_from(size_of_val(preference_name_buffer.as_slice())).map_err(io::Error::other)?;
    let mut preference_folder_name = PreferenceFolderName {
        preference_length,
        preference_maximum_length: preference_length,
        preference_buffer: preference_name_buffer.as_mut_ptr(),
    };
    let preference_object_attribute = PreferenceObjectAttribute {
        preference_length: size_of::<PreferenceObjectAttribute>() as u32,
        preference_parent_file: preference_parent_file.as_raw_handle(),
        preference_folder_name: &mut preference_folder_name,
        preference_attribute: 0x40,
        preference_security_descriptor: null_mut(),
        preference_security_quality: null_mut(),
    };
    let mut preference_status_block = PreferenceStatusBlock::default();
    let mut preference_file_pointer = null_mut();
    let preference_status = unsafe {
        NtCreateFile(
            &mut preference_file_pointer,
            0x0010_0080,
            &preference_object_attribute,
            &mut preference_status_block,
            null(),
            0,
            3,
            2,
            0x0020_0021,
            null(),
            0,
        )
    };
    if preference_status as u32 == 0xc0000035 {
        return Ok(None);
    }
    if preference_status != 0 || preference_file_pointer.is_null() {
        return Err(io::Error::other(format!(
            "workspace directory status {preference_status:#x}"
        )));
    }
    let preference_folder_file = unsafe { File::from_raw_handle(preference_file_pointer) };
    if preference_status_block.preference_information != 2 {
        return Err(io::Error::other("unconfirmed directory creation"));
    }
    Ok(Some(preference_folder_file))
}
