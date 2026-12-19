use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use cadroue_infrastructure::preference::contract::{
    PreferenceCleanRefusal, PreferenceFileRefusal, PremisesRefusal,
};

use super::codec::{preference_content_format, preference_content_parse};
use super::storage::{
    PREFERENCE_FOLDER_FLAG, PREFERENCE_HOLD_NAME, PREFERENCE_LINK_FLAG, preference_atomic_write,
    preference_content_check, preference_folder_open, preference_folder_prepare,
    preference_hold_claim, preference_number_read,
};
use cadroue_infrastructure::preference::contract::PreferenceData;

pub(super) fn preference_content_build(
    preference_data: &PreferenceData,
    preference_default: PreferenceData,
) -> Result<String, PreferenceFileRefusal> {
    let preference_content = preference_content_format(preference_data);
    preference_content_check(&preference_content)?;
    if preference_content_parse(&preference_content, preference_default, &mut Vec::new())
        != *preference_data
    {
        return Err(PreferenceFileRefusal::PreferenceFileValue);
    }
    Ok(preference_content)
}

pub(super) fn preference_root_check(
    preference_active_number: Option<[[u32; 3]; 2]>,
    preference_target: &Path,
) -> bool {
    preference_folder_prepare(preference_target, false).is_ok_and(
        |(_, _, preference_target_number)| {
            preference_active_number.is_some_and(|[preference_root_number, _]| {
                preference_target_number == preference_root_number
            })
        },
    )
}

pub(super) struct PreferenceMoveTransfer {
    pub(super) preference_active_path: PathBuf,
    pub(super) preference_folder_list: Vec<File>,
    pub(super) preference_hold_file: File,
    pub(super) preference_active_number: [[u32; 3]; 2],
}

pub(super) fn preference_claim_convert(
    preference_error: PreferenceCleanRefusal,
) -> PreferenceFileRefusal {
    match preference_error {
        PreferenceCleanRefusal::PreferenceCleanOperation(preference_reason) => {
            PreferenceFileRefusal::PreferenceFileOperation(preference_reason)
        }
        PreferenceCleanRefusal::PreferenceCleanSetting(preference_reason) => preference_reason,
    }
}

pub(super) fn preference_folder_move(
    preference_file_path: &Path,
    preference_old_root: &Path,
    preference_target: &Path,
    preference_content: &str,
) -> Result<Option<PreferenceMoveTransfer>, PreferenceFileRefusal> {
    if preference_nesting_check(preference_old_root, preference_target) {
        return Err(PreferenceFileRefusal::PreferenceFileOperation(
            PremisesRefusal::PremisesRefusalInvalidity(
                "A workspace cannot be moved inside itself.".into(),
            ),
        ));
    }
    let preference_io_convert = |preference_error: io::Error| {
        PreferenceFileRefusal::PreferenceFileOperation(
            PremisesRefusal::PremisesRefusalUnavailability(preference_error.to_string()),
        )
    };
    if preference_occupancy_check(preference_target).map_err(preference_io_convert)? {
        return Ok(None);
    }
    let preference_created_flag = fs::symlink_metadata(preference_target)
        .is_err_and(|preference_error| preference_error.kind() == ErrorKind::NotFound);
    let (preference_active_path, preference_folder_list, preference_root_number) =
        preference_folder_prepare(preference_target, true).map_err(preference_io_convert)?;
    let preference_hold_file = match preference_hold_claim(&preference_active_path, true) {
        Ok(preference_file) => preference_file,
        Err(preference_error) => {
            drop(preference_folder_list);
            preference_target_clear(&preference_active_path, preference_created_flag);
            return Err(preference_claim_convert(preference_error));
        }
    };
    let preference_hold_number =
        match preference_number_read(&preference_hold_file, true).and_then(|preference_number| {
            preference_folder_copy(preference_old_root, &preference_active_path)?;
            Ok(preference_number)
        }) {
            Ok(preference_number) => preference_number,
            Err(preference_error) => {
                drop(preference_hold_file);
                drop(preference_folder_list);
                preference_target_clear(&preference_active_path, preference_created_flag);
                return Err(preference_io_convert(preference_error));
            }
        };
    if let Err(preference_error) = preference_atomic_write(preference_file_path, preference_content)
    {
        drop(preference_hold_file);
        drop(preference_folder_list);
        preference_target_clear(&preference_active_path, preference_created_flag);
        return Err(preference_error);
    }
    Ok(Some(PreferenceMoveTransfer {
        preference_active_path,
        preference_folder_list,
        preference_hold_file,
        preference_active_number: [preference_root_number, preference_hold_number],
    }))
}

pub(super) fn preference_occupancy_check(preference_target: &Path) -> io::Result<bool> {
    let preference_metadata = match fs::symlink_metadata(preference_target) {
        Ok(preference_metadata) => preference_metadata,
        Err(preference_error) if preference_error.kind() == ErrorKind::NotFound => {
            return Ok(false);
        }
        Err(preference_error) => return Err(preference_error),
    };
    if !preference_metadata.is_dir() {
        return Ok(true);
    }
    Ok(fs::read_dir(preference_target)?.next().is_some())
}

fn preference_path_normalize(preference_path: &Path) -> Vec<String> {
    let mut preference_tail = Vec::new();
    let mut preference_cursor = preference_path;
    let preference_base_path = loop {
        match preference_cursor.canonicalize() {
            Ok(preference_real_path) => break preference_real_path,
            Err(_) => match (preference_cursor.file_name(), preference_cursor.parent()) {
                (Some(preference_name), Some(preference_parent)) => {
                    preference_tail.push(preference_name.to_os_string());
                    preference_cursor = preference_parent;
                }
                _ => break PathBuf::from(preference_cursor),
            },
        }
    };
    let mut preference_full_path = preference_base_path;
    while let Some(preference_segment) = preference_tail.pop() {
        preference_full_path.push(preference_segment);
    }
    preference_full_path
        .components()
        .map(|preference_part| {
            preference_part
                .as_os_str()
                .to_string_lossy()
                .to_ascii_lowercase()
        })
        .collect()
}

pub(super) fn preference_nesting_check(preference_source: &Path, preference_target: &Path) -> bool {
    let preference_source_parts = preference_path_normalize(preference_source);
    let preference_target_parts = preference_path_normalize(preference_target);
    preference_target_parts.starts_with(&preference_source_parts)
        || preference_source_parts.starts_with(&preference_target_parts)
}

pub(super) fn preference_folder_copy(
    preference_source: &Path,
    preference_target: &Path,
) -> io::Result<()> {
    for preference_entry in fs::read_dir(preference_source)? {
        let preference_entry = preference_entry?;
        let preference_name = preference_entry.file_name();
        if preference_name == PREFERENCE_HOLD_NAME {
            continue;
        }
        preference_entry_copy(
            &preference_entry.path(),
            &preference_target.join(preference_name),
        )?;
    }
    Ok(())
}

pub(super) fn preference_entry_copy(
    preference_source: &Path,
    preference_target: &Path,
) -> io::Result<()> {
    let preference_metadata = fs::symlink_metadata(preference_source)?;
    if preference_metadata.file_type().is_symlink()
        || preference_metadata.file_attributes() & PREFERENCE_FOLDER_FLAG != 0
    {
        return Err(io::Error::other("unsafe workspace entry"));
    }
    if preference_metadata.is_dir() {
        let _ = preference_folder_open(preference_source)?;
        fs::create_dir_all(preference_target)?;
        return preference_folder_copy(preference_source, preference_target);
    }
    let mut preference_file = OpenOptions::new()
        .read(true)
        .custom_flags(PREFERENCE_LINK_FLAG)
        .open(preference_source)?;
    preference_number_read(&preference_file, true)?;
    let mut preference_output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(PREFERENCE_LINK_FLAG)
        .open(preference_target)?;
    io::copy(&mut preference_file, &mut preference_output)?;
    Ok(())
}

pub(super) fn preference_target_clear(preference_target: &Path, preference_created_flag: bool) {
    preference_folder_remove(preference_target, false);
    if preference_created_flag {
        let _ = fs::remove_dir(preference_target);
    }
}

pub(super) fn preference_folder_remove(preference_source: &Path, preference_keep_hold: bool) {
    let Ok(preference_reader) = fs::read_dir(preference_source) else {
        return;
    };
    for preference_entry in preference_reader.flatten() {
        if preference_keep_hold
            && preference_entry
                .file_name()
                .eq_ignore_ascii_case(PREFERENCE_HOLD_NAME)
        {
            continue;
        }
        let preference_path = preference_entry.path();
        match preference_entry.file_type() {
            Ok(preference_kind) if preference_kind.is_dir() => {
                let _ = fs::remove_dir_all(&preference_path);
            }
            Ok(_) => {
                let _ = fs::remove_file(&preference_path);
            }
            Err(_) => {}
        }
    }
}

pub(super) fn preference_hold_remove(preference_source: &Path) {
    let _ = fs::remove_file(preference_source.join(PREFERENCE_HOLD_NAME));
    let _ = fs::remove_dir(preference_source);
}
