use std::ffi::c_void;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::os::windows::{
    fs::{MetadataExt, OpenOptionsExt},
    io::AsRawHandle,
};
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::preference::contract::{
    PreferenceCleanRefusal, PreferenceData, PreferenceFileRefusal, PremisesAction, PremisesIssue,
    PremisesRefusal, PremisesSummary,
};

pub(super) fn preference_folder_resolve(
    preference_root: &Path,
    preference_data: &PreferenceData,
) -> PathBuf {
    let preference_target = preference_data.preference_workspace_folder.trim();
    if preference_target.is_empty() {
        preference_root.join("workspace")
    } else {
        PathBuf::from(preference_target)
    }
}

pub(super) fn preference_path_check(preference_path: &Path) -> bool {
    preference_path.is_absolute()
        && preference_path.parent().is_some()
        && preference_path
            .components()
            .all(|preference_component| match preference_component {
                Component::Prefix(preference_entry) => matches!(
                    preference_entry.kind(),
                    Prefix::Disk(_) | Prefix::VerbatimDisk(_)
                ),
                Component::RootDir => true,
                Component::Normal(preference_entry) => {
                    preference_entry
                        .to_str()
                        .is_some_and(|preference_entry_name| {
                            !preference_entry_name.ends_with([' ', '.'])
                                && !preference_entry_name.contains([':', '\r', '\n', '/', '\\'])
                        })
                }
                _ => false,
            })
}

pub(super) fn preference_content_check(
    preference_content: &str,
) -> Result<(), PreferenceFileRefusal> {
    let preference_workspace_count = preference_content
        .lines()
        .filter(|preference_line| {
            preference_line
                .split_once('=')
                .is_some_and(|(preference_key, _)| preference_key.trim() == "workspace_folder")
        })
        .count();
    if preference_workspace_count != 1 || preference_content.contains('\0') {
        return Err(PreferenceFileRefusal::PreferenceFileIntegrity);
    }
    Ok(())
}

fn preference_record_check(preference_path: &Path) -> bool {
    preference_path
        .extension()
        .is_some_and(|preference_ending| preference_ending.eq_ignore_ascii_case("cad"))
}

#[repr(C)]
#[derive(Default)]
struct PreferenceFileInformation {
    preference_attribute: u32,
    preference_creation_time: [u32; 2],
    preference_access_time: [u32; 2],
    preference_write_time: [u32; 2],
    preference_volume_number: u32,
    preference_size_list: [u32; 2],
    preference_link_count: u32,
    preference_file_index: [u32; 2],
}
pub(super) const PREFERENCE_HOLD_NAME: &str = "workspace.lock";
const PREFERENCE_RETRY_ATTEMPTS: u32 = 5;
const PREFERENCE_RETRY_DELAY: u64 = 20;
pub(super) const PREFERENCE_LINK_FLAG: u32 = 0x0020_0000;
const PREFERENCE_BACKUP_FLAG: u32 = 0x0200_0000;
const PREFERENCE_SHARE_FLAG: u32 = 3;
const PREFERENCE_REMOVAL_FLAG: u32 = 0x10000;
const PREFERENCE_ACCESS_FLAG: u32 = 0x80;
pub(super) const PREFERENCE_FOLDER_FLAG: u32 = 0x400;
static PREFERENCE_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileInformationByHandle(
        preference_file: *mut c_void,
        preference_buffer: *mut PreferenceFileInformation,
    ) -> i32;
    fn SetFileInformationByHandle(
        preference_file: *mut c_void,
        preference_class: i32,
        preference_buffer: *const u8,
        preference_length: u32,
    ) -> i32;
}

pub(super) fn preference_failure_create(
    preference_reason: impl ToString,
) -> PreferenceCleanRefusal {
    PreferenceCleanRefusal::PreferenceCleanOperation(
        PremisesRefusal::PremisesRefusalUnavailability(preference_reason.to_string()),
    )
}

pub(super) fn preference_folder_open(preference_path: &Path) -> io::Result<File> {
    let preference_file = OpenOptions::new()
        .access_mode(PREFERENCE_ACCESS_FLAG)
        .share_mode(PREFERENCE_SHARE_FLAG)
        .custom_flags(PREFERENCE_LINK_FLAG | PREFERENCE_BACKUP_FLAG)
        .open(preference_path)?;
    let preference_metadata = preference_file.metadata()?;
    if !preference_metadata.is_dir()
        || preference_metadata.file_attributes() & PREFERENCE_FOLDER_FLAG != 0
    {
        return Err(io::Error::other("unsafe workspace folder"));
    }
    Ok(preference_file)
}

pub(super) fn preference_number_read(
    preference_file: &File,
    preference_file_status: bool,
) -> io::Result<[u32; 3]> {
    let mut preference_information = PreferenceFileInformation::default();
    if unsafe {
        GetFileInformationByHandle(preference_file.as_raw_handle(), &mut preference_information)
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    if preference_information.preference_attribute & PREFERENCE_FOLDER_FLAG != 0
        || (preference_file_status
            && (preference_information.preference_link_count != 1
                || !preference_file.metadata()?.is_file()))
    {
        return Err(io::Error::other("unsafe workspace entry"));
    }
    let [preference_high_number, preference_low_number] =
        preference_information.preference_file_index;
    if preference_high_number == 0 && preference_low_number == 0 {
        return Err(io::Error::other(
            "workspace entry has no stable file number",
        ));
    }
    Ok([
        preference_information.preference_volume_number,
        preference_high_number,
        preference_low_number,
    ])
}

pub(super) fn preference_hold_claim(
    preference_folder: &Path,
    preference_initial_status: bool,
) -> Result<File, PreferenceCleanRefusal> {
    let preference_hold_path = preference_folder.join(PREFERENCE_HOLD_NAME);
    let preference_file = OpenOptions::new()
        .create(preference_initial_status)
        .write(true)
        .share_mode(PREFERENCE_SHARE_FLAG)
        .custom_flags(PREFERENCE_LINK_FLAG)
        .open(preference_hold_path)
        .map_err(preference_failure_create)?;
    for preference_attempt in 0..PREFERENCE_RETRY_ATTEMPTS {
        match preference_file.try_lock() {
            Ok(()) => return Ok(preference_file),
            Err(TryLockError::WouldBlock) if preference_attempt + 1 < PREFERENCE_RETRY_ATTEMPTS => {
                thread::sleep(Duration::from_millis(PREFERENCE_RETRY_DELAY))
            }
            Err(TryLockError::WouldBlock) => break,
            Err(TryLockError::Error(preference_error)) => {
                return Err(preference_failure_create(preference_error));
            }
        }
    }
    Err(PreferenceCleanRefusal::PreferenceCleanOperation(
        PremisesRefusal::PremisesRefusalOccupancy("workspace operation in progress".into()),
    ))
}

fn preference_record_remove(preference_path: &Path) -> io::Result<()> {
    let preference_file = OpenOptions::new()
        .access_mode(PREFERENCE_ACCESS_FLAG | PREFERENCE_REMOVAL_FLAG)
        .share_mode(0)
        .custom_flags(PREFERENCE_LINK_FLAG)
        .open(preference_path)?;
    preference_number_read(&preference_file, true)?;
    let preference_removal = 1u8;
    if unsafe {
        SetFileInformationByHandle(preference_file.as_raw_handle(), 4, &preference_removal, 1)
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(super) fn preference_folder_clear(
    preference_folder: &Path,
    premises_action: PremisesAction,
) -> Result<PremisesSummary, PreferenceCleanRefusal> {
    let preference_entry_list = fs::read_dir(preference_folder)
        .and_then(|preference_reader| preference_reader.collect::<io::Result<Vec<_>>>())
        .map_err(preference_failure_create)?;
    let preference_restoration =
        matches!(premises_action, PremisesAction::PremisesActionRestoration);
    let mut premises_removed_count = 0;
    let mut premises_kept_count = 0;
    let mut premises_issues = Vec::new();
    for preference_entry in preference_entry_list {
        if preference_entry.file_name() == PREFERENCE_HOLD_NAME {
            continue;
        }
        let preference_path = preference_entry.path();
        if !preference_restoration && !preference_record_check(&preference_path) {
            premises_kept_count += 1;
            continue;
        }
        let preference_removal_result = if preference_restoration {
            match preference_entry.file_type() {
                Ok(preference_kind) if preference_kind.is_symlink() => {
                    Err(io::Error::other("unsafe workspace entry"))
                }
                Ok(preference_kind) if preference_kind.is_dir() => {
                    preference_folder_open(&preference_path)
                        .map(drop)
                        .and_then(|()| fs::remove_dir_all(&preference_path))
                }
                Ok(_) => preference_record_remove(&preference_path),
                Err(preference_error) => Err(preference_error),
            }
        } else {
            preference_record_remove(&preference_path)
        };
        match preference_removal_result {
            Ok(()) => premises_removed_count += 1,
            Err(preference_error) => {
                premises_kept_count += 1;
                premises_issues.push(PremisesIssue {
                    premises_issue_entry: preference_path.to_string_lossy().into_owned(),
                    premises_issue_reason: preference_error.to_string(),
                });
            }
        }
    }
    Ok(PremisesSummary {
        premises_summary_action: premises_action,
        premises_removed_count,
        premises_kept_count,
        premises_empty_status: premises_kept_count == 0,
        premises_issue_list: premises_issues,
    })
}

pub(super) fn preference_atomic_write(
    preference_target: &Path,
    preference_content: &str,
) -> Result<(), PreferenceFileRefusal> {
    let preference_sequence = PREFERENCE_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let mut preference_temp_name = preference_target.as_os_str().to_os_string();
    preference_temp_name.push(format!(".tmp.{}.{preference_sequence}", std::process::id()));
    let preference_temp_path = PathBuf::from(preference_temp_name);
    let mut preference_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&preference_temp_path)
        .map_err(|preference_error| {
            PreferenceFileRefusal::PreferenceFileFailure(preference_error.to_string())
        })?;
    let preference_write_result = preference_file
        .write_all(preference_content.as_bytes())
        .and_then(|()| preference_file.sync_all());
    drop(preference_file);
    if let Err(preference_error) = preference_write_result {
        let _ = fs::remove_file(&preference_temp_path);
        return Err(PreferenceFileRefusal::PreferenceFileFailure(
            preference_error.to_string(),
        ));
    }
    let mut preference_attempt = 0;
    loop {
        match fs::rename(&preference_temp_path, preference_target) {
            Ok(()) => return Ok(()),
            Err(preference_error)
                if (preference_error.kind() == ErrorKind::PermissionDenied
                    || matches!(preference_error.raw_os_error(), Some(5 | 32 | 33)))
                    && preference_attempt + 1 < PREFERENCE_RETRY_ATTEMPTS =>
            {
                preference_attempt += 1;
                thread::sleep(Duration::from_millis(PREFERENCE_RETRY_DELAY));
            }
            Err(preference_error) => {
                let _ = fs::remove_file(&preference_temp_path);
                return Err(PreferenceFileRefusal::PreferenceFileFailure(
                    preference_error.to_string(),
                ));
            }
        }
    }
}

pub(super) fn preference_folder_prepare(
    preference_target: &Path,
    preference_initial_status: bool,
) -> io::Result<(PathBuf, Vec<File>, [u32; 3])> {
    let preference_target_file = if preference_initial_status {
        let preference_parent_path = preference_target
            .parent()
            .ok_or_else(|| io::Error::other("workspace parent missing"))?;
        fs::create_dir_all(preference_parent_path)?;
        let preference_parent_file = preference_folder_open(preference_parent_path)?;
        let preference_file_name = preference_target
            .file_name()
            .and_then(|preference_entry| preference_entry.to_str())
            .ok_or_else(|| io::Error::other("invalid workspace name"))?;
        match super::creation::preference_folder_create(
            &preference_parent_file,
            preference_file_name,
        )? {
            Some(preference_file) => preference_file,
            None => preference_folder_open(preference_target)?,
        }
    } else {
        preference_folder_open(preference_target)?
    };
    let preference_target_number = preference_number_read(&preference_target_file, false)?;
    let preference_active_path = preference_target.canonicalize()?;
    if !preference_path_check(&preference_active_path) {
        return Err(io::Error::other("unsafe resolved workspace"));
    }
    let mut preference_folder_list = Vec::new();
    let mut preference_parent_list = preference_active_path
        .ancestors()
        .skip(1)
        .filter(|preference_path| preference_path.parent().is_some())
        .collect::<Vec<_>>();
    while let Some(preference_parent_path) = preference_parent_list.pop() {
        preference_folder_list.push(preference_folder_open(preference_parent_path)?);
    }
    let preference_folder_file = preference_folder_open(&preference_active_path)?;
    if preference_number_read(&preference_folder_file, false)? != preference_target_number {
        return Err(io::Error::other("workspace changed during activation"));
    }
    preference_folder_list.push(preference_folder_file);
    Ok((
        preference_active_path,
        preference_folder_list,
        preference_target_number,
    ))
}
