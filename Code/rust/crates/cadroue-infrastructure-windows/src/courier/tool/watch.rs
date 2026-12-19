use std::ffi::{OsStr, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::{
    fs::OpenOptionsExt,
    io::{AsRawHandle, FromRawHandle, OwnedHandle},
};
use std::path::Path;

use super::{
    COURIER_BACKUP_SEMANTICS, COURIER_READER_SHARING, COURIER_REDIRECT_FLAG,
    COURIER_WRITER_SHARING, courier_status_check,
};

const COURIER_LISTING_ACCESS: u32 = 1;
const COURIER_OVERLAP_FLAG: u32 = 0x4000_0000;
const COURIER_WATCHER_SCOPE: u32 = 1;
const COURIER_WATCHER_WORDS: usize = 2_048;
const COURIER_PENDING_CODE: i32 = 996;

#[repr(C)]
#[derive(Default)]
struct CourierOverlap {
    courier_overlap_state: [usize; 2],
    courier_overlap_offset: [u32; 2],
    courier_overlap_event: isize,
}

pub(super) struct CourierWatcher {
    courier_watcher_folder: File,
    courier_watcher_event: OwnedHandle,
    courier_watcher_name: String,
    courier_watcher_buffer: Box<[u32; COURIER_WATCHER_WORDS]>,
    courier_watcher_overlap: Box<CourierOverlap>,
}

impl Drop for CourierWatcher {
    fn drop(&mut self) {
        let mut courier_count = 0;
        unsafe {
            if CancelIoEx(
                self.courier_watcher_folder.as_raw_handle(),
                &mut *self.courier_watcher_overlap,
            ) != 0
            {
                let _ = GetOverlappedResult(
                    self.courier_watcher_folder.as_raw_handle(),
                    &mut *self.courier_watcher_overlap,
                    &mut courier_count,
                    1,
                );
            }
        }
    }
}

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn CancelIoEx(file: *mut c_void, overlap: *mut CourierOverlap) -> i32;
    fn CreateEventW(
        attributes: *mut c_void,
        manual: i32,
        initial: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn GetOverlappedResult(
        file: *mut c_void,
        overlap: *mut CourierOverlap,
        count: *mut u32,
        wait: i32,
    ) -> i32;
    fn ReadDirectoryChangesW(
        directory: *mut c_void,
        buffer: *mut c_void,
        capacity: u32,
        subtree: i32,
        filter: u32,
        count: *mut u32,
        overlap: *mut CourierOverlap,
        routine: *mut c_void,
    ) -> i32;
    fn ResetEvent(event: *mut c_void) -> i32;
}

pub(super) fn courier_watcher_open(courier_target: &Path) -> io::Result<CourierWatcher> {
    let courier_refusal_create = || io::Error::other("the executable folder cannot be watched");
    let courier_folder = courier_target.parent().ok_or_else(courier_refusal_create)?;
    let courier_name = courier_target
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(courier_refusal_create)?;
    let courier_directory = OpenOptions::new()
        .access_mode(COURIER_LISTING_ACCESS)
        .share_mode(COURIER_READER_SHARING | COURIER_WRITER_SHARING)
        .custom_flags(COURIER_BACKUP_SEMANTICS | COURIER_REDIRECT_FLAG | COURIER_OVERLAP_FLAG)
        .open(courier_folder)?;
    let courier_event = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
    if courier_event.is_null() {
        return Err(io::Error::last_os_error());
    }
    let mut courier_watcher = CourierWatcher {
        courier_watcher_folder: courier_directory,
        courier_watcher_event: unsafe { OwnedHandle::from_raw_handle(courier_event) },
        courier_watcher_name: courier_name.to_owned(),
        courier_watcher_buffer: Box::new([0; COURIER_WATCHER_WORDS]),
        courier_watcher_overlap: Box::default(),
    };
    courier_watcher_start(&mut courier_watcher)?;
    Ok(courier_watcher)
}

fn courier_watcher_start(courier_watcher: &mut CourierWatcher) -> io::Result<()> {
    courier_status_check(unsafe {
        ResetEvent(courier_watcher.courier_watcher_event.as_raw_handle())
    })?;
    *courier_watcher.courier_watcher_overlap = CourierOverlap {
        courier_overlap_event: courier_watcher.courier_watcher_event.as_raw_handle() as isize,
        ..CourierOverlap::default()
    };
    courier_status_check(unsafe {
        ReadDirectoryChangesW(
            courier_watcher.courier_watcher_folder.as_raw_handle(),
            courier_watcher.courier_watcher_buffer.as_mut_ptr().cast(),
            size_of::<[u32; COURIER_WATCHER_WORDS]>() as u32,
            0,
            COURIER_WATCHER_SCOPE,
            std::ptr::null_mut(),
            &mut *courier_watcher.courier_watcher_overlap,
            std::ptr::null_mut(),
        )
    })
}

pub(super) fn courier_watcher_check(courier_watcher: &mut CourierWatcher) -> Result<(), String> {
    loop {
        let mut courier_count = 0;
        let courier_status = unsafe {
            GetOverlappedResult(
                courier_watcher.courier_watcher_folder.as_raw_handle(),
                &mut *courier_watcher.courier_watcher_overlap,
                &mut courier_count,
                0,
            )
        };
        if courier_status == 0 {
            let courier_failure = io::Error::last_os_error();
            if courier_failure.raw_os_error() == Some(COURIER_PENDING_CODE) {
                return Ok(());
            }
            return Err(format!(
                "the executable folder watch failed: {courier_failure}"
            ));
        }
        if courier_count == 0 {
            return Err("the executable folder watch overflowed".to_owned());
        }
        let courier_bytes: Vec<u8> = courier_watcher
            .courier_watcher_buffer
            .iter()
            .flat_map(|courier_word| courier_word.to_ne_bytes())
            .take(courier_count as usize)
            .collect();
        if courier_watcher_match(&courier_bytes, &courier_watcher.courier_watcher_name) {
            return Err("a name like the held executable changed in its folder".to_owned());
        }
        courier_watcher_start(courier_watcher).map_err(|courier_failure| {
            format!("the executable folder watch could not be rearmed: {courier_failure}")
        })?;
    }
}

fn courier_watcher_match(courier_bytes: &[u8], courier_name: &str) -> bool {
    let courier_word_read = |courier_at: usize| {
        courier_bytes
            .get(courier_at..courier_at.saturating_add(4))
            .and_then(|courier_slice| courier_slice.try_into().ok())
            .map(u32::from_ne_bytes)
    };
    let courier_reference = courier_name.to_uppercase();
    let mut courier_offset = 0usize;
    loop {
        let (Some(courier_distance), Some(courier_length)) = (
            courier_word_read(courier_offset),
            courier_word_read(courier_offset.saturating_add(8)),
        ) else {
            return true;
        };
        let courier_position = courier_offset.saturating_add(12);
        let Some(courier_units) = courier_bytes
            .get(courier_position..courier_position.saturating_add(courier_length as usize))
            .map(|courier_slice| {
                courier_slice
                    .chunks_exact(2)
                    .map(|courier_pair| {
                        <[u8; 2]>::try_from(courier_pair)
                            .map(u16::from_ne_bytes)
                            .unwrap_or_default()
                    })
                    .collect::<Vec<u16>>()
            })
        else {
            return true;
        };
        let courier_event = String::from_utf16_lossy(&courier_units);
        if courier_event.contains('~') || courier_event.to_uppercase() == courier_reference {
            return true;
        }
        if courier_distance == 0 {
            return false;
        }
        courier_offset = courier_offset.saturating_add(courier_distance as usize);
    }
}
