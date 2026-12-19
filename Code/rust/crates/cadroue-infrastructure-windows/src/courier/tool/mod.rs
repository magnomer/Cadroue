use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::{
    ffi::OsStringExt,
    fs::{MetadataExt, OpenOptionsExt},
};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::Mutex;

use cadroue_infrastructure::courier::contract::{
    CourierExecutableFailure, CourierExecutableOrder, CourierExecutableTarget, CourierFingerprint,
    CourierOrder,
};

mod image;
mod watch;

use image::{
    courier_child_read, courier_fingerprint_read, courier_native_read, courier_start_read,
    courier_target_read, courier_volume_check,
};
use watch::CourierWatcher;

const COURIER_READER_SHARING: u32 = 1;
const COURIER_WRITER_SHARING: u32 = 2;
const COURIER_REMOVAL_SHARING: u32 = 4;
const COURIER_TRAVERSE_ACCESS: u32 = 0x20;
const COURIER_ATTRIBUTE_ACCESS: u32 = 0x80;
const COURIER_BACKUP_SEMANTICS: u32 = 0x0200_0000;
const COURIER_REDIRECT_FLAG: u32 = 0x0020_0000;
const COURIER_REDIRECT_ATTRIBUTE: u32 = 0x400;

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn GetSystemDirectoryW(buffer: *mut u16, capacity: u32) -> u32;
    fn GetWindowsDirectoryW(buffer: *mut u16, capacity: u32) -> u32;
}

pub(super) struct CourierLease {
    pub(super) courier_target_path: String,
    pub(super) courier_start_path: String,
    pub(super) courier_target_fingerprint: CourierFingerprint,
    courier_native_name: String,
    _courier_handles: Vec<File>,
    courier_watcher: Mutex<CourierWatcher>,
}

pub(super) fn courier_executable_prepare(
    courier_target: &CourierExecutableTarget,
    courier_cancellation: &dyn Fn() -> bool,
) -> Result<CourierLease, CourierExecutableFailure> {
    courier_stop_check(courier_cancellation)?;
    let courier_lease = courier_executable_open(courier_target, courier_cancellation);
    courier_stop_check(courier_cancellation)?;
    courier_lease
}

pub(super) fn courier_executable_validate(
    courier_target: &CourierExecutableTarget,
    courier_target_path: &Path,
    courier_target_fingerprint: &CourierFingerprint,
    courier_cancellation: &dyn Fn() -> bool,
) -> Result<(), CourierExecutableFailure> {
    courier_stop_check(courier_cancellation)?;
    let courier_current_fingerprint = courier_target_open(
        courier_target,
        COURIER_READER_SHARING | COURIER_WRITER_SHARING | COURIER_REMOVAL_SHARING,
    )
    .map(|(_, courier_fingerprint, _)| courier_fingerprint);
    let courier_image = courier_image_open(courier_target_path, courier_target_fingerprint);
    courier_stop_check(courier_cancellation)?;
    if courier_current_fingerprint.map_err(courier_failure_read)? != *courier_target_fingerprint
        || courier_image.map_err(courier_failure_read)?.is_none()
    {
        return Err(CourierExecutableFailure::CourierExecutableDrift);
    }
    Ok(())
}

fn courier_executable_open(
    courier_target: &CourierExecutableTarget,
    courier_cancellation: &dyn Fn() -> bool,
) -> Result<CourierLease, CourierExecutableFailure> {
    let (courier_path, courier_fingerprint, courier_file) =
        courier_target_open(courier_target, COURIER_READER_SHARING)
            .map_err(courier_failure_read)?;
    courier_volume_check(&courier_file).map_err(courier_failure_read)?;

    let courier_target = Path::new(&courier_path);
    let mut courier_folders: Vec<_> = courier_target
        .ancestors()
        .skip(1)
        .filter(|courier_path| courier_path.file_name().is_some())
        .collect();
    courier_folders.reverse();
    let mut courier_handles = Vec::new();
    for courier_folder in courier_folders {
        courier_stop_check(courier_cancellation)?;
        courier_handles.push(courier_folder_open(courier_folder).map_err(courier_failure_read)?);
    }
    let courier_watcher =
        watch::courier_watcher_open(courier_target).map_err(courier_failure_read)?;

    let Some(courier_image) =
        courier_image_open(courier_target, &courier_fingerprint).map_err(courier_failure_read)?
    else {
        return Err(CourierExecutableFailure::CourierExecutableUnavailability(
            "the executable could not be pinned through its canonical path".to_owned(),
        ));
    };
    for courier_folder in &courier_handles {
        let courier_metadata = courier_folder.metadata().map_err(courier_failure_read)?;
        if courier_metadata.file_attributes() & COURIER_REDIRECT_ATTRIBUTE != 0 {
            return Err(CourierExecutableFailure::CourierExecutableUnavailability(
                "a canonical executable directory was redirected while the tool was opened"
                    .to_owned(),
            ));
        }
    }
    let courier_native_name = courier_native_read(&courier_image).map_err(courier_failure_read)?;
    let courier_start_path = courier_start_read(&courier_image).map_err(courier_failure_read)?;
    drop(courier_file);
    courier_handles.push(courier_image);
    Ok(CourierLease {
        courier_target_path: courier_path,
        courier_start_path,
        courier_target_fingerprint: courier_fingerprint,
        courier_native_name,
        _courier_handles: courier_handles,
        courier_watcher: Mutex::new(courier_watcher),
    })
}

pub(super) fn courier_child_confirm(
    courier_child: &Child,
    courier_lease: &CourierLease,
) -> Result<(), String> {
    let courier_image = courier_child_read(courier_child).map_err(|courier_failure| {
        format!("the started image could not be named: {courier_failure}")
    })?;
    if courier_image != courier_lease.courier_native_name {
        return Err("the started image is not the held executable".to_owned());
    }
    courier_target_check(courier_lease)?;
    let mut courier_watcher = courier_lease
        .courier_watcher
        .lock()
        .map_err(|_| "the executable folder watch is unavailable".to_owned())?;
    watch::courier_watcher_check(&mut courier_watcher)
}

pub(super) fn courier_order_read(
    courier_lease: &CourierLease,
    courier_order: CourierExecutableOrder,
) -> CourierOrder {
    CourierOrder {
        courier_order_executable: courier_lease.courier_start_path.clone(),
        courier_order_arguments: courier_order.courier_order_arguments,
        courier_order_deadline: courier_order.courier_order_deadline,
        courier_order_output: courier_order.courier_order_output,
        courier_order_diagnostic: courier_order.courier_order_diagnostic,
        courier_order_tail: false,
    }
}

pub(super) fn courier_target_check(courier_lease: &CourierLease) -> Result<(), String> {
    match courier_image_open(
        Path::new(&courier_lease.courier_target_path),
        &courier_lease.courier_target_fingerprint,
    ) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err("the tool's launch path no longer names the held executable".to_owned()),
        Err(courier_failure) => Err(format!(
            "the tool's launch path could not be checked: {courier_failure}"
        )),
    }
}

pub(super) fn courier_status_check(courier_status: i32) -> io::Result<()> {
    if courier_status == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn courier_target_open(
    courier_target: &CourierExecutableTarget,
    courier_sharing: u32,
) -> io::Result<(String, CourierFingerprint, File)> {
    let courier_path = courier_executable_find(courier_target)?;
    let courier_file = courier_file_open(&courier_path, courier_sharing, 0)?;
    let courier_path = courier_target_read(&courier_file)?;
    let courier_fingerprint = courier_fingerprint_read(&courier_file)?;
    Ok((courier_path, courier_fingerprint, courier_file))
}

fn courier_image_open(
    courier_path: &Path,
    courier_fingerprint: &CourierFingerprint,
) -> io::Result<Option<File>> {
    let courier_image =
        courier_file_open(courier_path, COURIER_READER_SHARING, COURIER_REDIRECT_FLAG)?;
    let courier_metadata = courier_image.metadata()?;
    Ok((courier_metadata.is_file()
        && courier_metadata.len() != 0
        && courier_metadata.file_attributes() & COURIER_REDIRECT_ATTRIBUTE == 0
        && courier_fingerprint_read(&courier_image)? == *courier_fingerprint)
        .then_some(courier_image))
}

fn courier_stop_check(
    courier_cancellation: &dyn Fn() -> bool,
) -> Result<(), CourierExecutableFailure> {
    if courier_cancellation() {
        return Err(CourierExecutableFailure::CourierExecutableCancellation);
    }
    Ok(())
}

fn courier_failure_read(courier_failure: io::Error) -> CourierExecutableFailure {
    CourierExecutableFailure::CourierExecutableUnavailability(format!(
        "the executable tool is unavailable: {courier_failure}"
    ))
}

fn courier_file_open(
    courier_path: &Path,
    courier_sharing: u32,
    courier_flags: u32,
) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(courier_sharing)
        .custom_flags(courier_flags)
        .open(courier_path)
}

fn courier_folder_open(courier_path: &Path) -> io::Result<File> {
    let courier_folder = OpenOptions::new()
        .access_mode(COURIER_TRAVERSE_ACCESS | COURIER_ATTRIBUTE_ACCESS)
        .share_mode(COURIER_READER_SHARING | COURIER_WRITER_SHARING)
        .custom_flags(COURIER_BACKUP_SEMANTICS | COURIER_REDIRECT_FLAG)
        .open(courier_path)?;
    let courier_metadata = courier_folder.metadata()?;
    if !courier_metadata.is_dir()
        || courier_metadata.file_attributes() & COURIER_REDIRECT_ATTRIBUTE != 0
    {
        return Err(io::Error::other(
            "a canonical executable directory was redirected",
        ));
    }
    Ok(courier_folder)
}

pub(super) fn courier_executable_find(
    courier_target: &CourierExecutableTarget,
) -> io::Result<PathBuf> {
    let courier_name = match courier_target {
        CourierExecutableTarget::CourierTargetPath(courier_path) => {
            return Ok(PathBuf::from(courier_path));
        }
        CourierExecutableTarget::CourierTargetName(courier_name) => courier_name,
    };

    let courier_folders = [
        std::env::current_exe()
            .ok()
            .and_then(|mut courier_path| courier_path.pop().then_some(courier_path)),
        courier_system_read(GetSystemDirectoryW),
        courier_system_read(GetWindowsDirectoryW),
    ];
    let courier_paths = std::env::var_os("PATH");
    courier_folders
        .into_iter()
        .flatten()
        .chain(courier_paths.iter().flat_map(std::env::split_paths))
        .filter(|courier_folder| courier_folder.is_absolute())
        .map(|courier_folder| courier_folder.join(courier_name))
        .filter_map(|courier_path| std::path::absolute(courier_path).ok())
        .find(|courier_path| {
            std::fs::metadata(courier_path).is_ok_and(|courier_metadata| courier_metadata.is_file())
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the executable was not found"))
}

fn courier_system_read(
    courier_folder: unsafe extern "system" fn(*mut u16, u32) -> u32,
) -> Option<PathBuf> {
    let mut courier_buffer = vec![0; 32_768];
    let courier_length =
        unsafe { courier_folder(courier_buffer.as_mut_ptr(), courier_buffer.len() as u32) }
            as usize;
    if courier_length == 0 {
        return None;
    }
    courier_buffer
        .get(..courier_length)
        .map(|courier_units| PathBuf::from(OsString::from_wide(courier_units)))
}
