use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use cadroue_infrastructure::chandler::contract::ChandlerWorldFailure;

const CHANDLER_LIBRARY_FOLDER: &str = "runtime";
const CHANDLER_FLYLEAF_LIBRARY: &str = "FlyleafLib.dll";

pub(super) fn chandler_file_write(
    chandler_path: &Path,
    chandler_bytes: &[u8],
) -> Result<(), ChandlerWorldFailure> {
    if let Some(chandler_parent) = chandler_path.parent()
        && !chandler_parent.as_os_str().is_empty()
    {
        fs::create_dir_all(chandler_parent).map_err(|chandler_error| {
            ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
        })?;
    }
    fs::write(chandler_path, chandler_bytes).map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })
}

pub(super) fn chandler_flyleaf_check(chandler_folder: &Path, chandler_target: &Path) -> bool {
    let Ok(chandler_full_folder) = std::path::absolute(chandler_folder) else {
        return false;
    };
    let Ok(chandler_full_target) = std::path::absolute(chandler_target) else {
        return false;
    };
    let chandler_folder_value = chandler_full_folder.to_string_lossy().to_ascii_lowercase();
    let chandler_target_value = chandler_full_target.to_string_lossy().to_ascii_lowercase();
    chandler_folder_value == chandler_target_value
        && !chandler_folder_value.contains("\\obj\\")
        && !chandler_folder_value.ends_with("\\ref")
        && !chandler_folder_value.ends_with("\\refint")
}

pub(super) fn chandler_source_read(
    chandler_source: &Path,
) -> Result<Vec<String>, ChandlerWorldFailure> {
    let mut chandler_results = Vec::new();
    let mut chandler_stack = vec![chandler_source.to_path_buf()];
    while let Some(chandler_folder) = chandler_stack.pop() {
        let Ok(chandler_entries) = fs::read_dir(&chandler_folder) else {
            continue;
        };
        for chandler_entry in chandler_entries.flatten() {
            let chandler_path = chandler_entry.path();
            if chandler_path.is_dir() {
                chandler_stack.push(chandler_path);
            } else if chandler_path
                .extension()
                .and_then(|chandler_value| chandler_value.to_str())
                .is_some_and(|chandler_value| chandler_value.eq_ignore_ascii_case("cs"))
            {
                chandler_results.push(chandler_path.to_string_lossy().into_owned());
            }
        }
    }
    chandler_results.sort();
    Ok(chandler_results)
}

pub(super) fn chandler_project_find(
    chandler_source: &Path,
    chandler_project_name: &str,
) -> Result<Option<PathBuf>, ChandlerWorldFailure> {
    let mut chandler_stack = vec![chandler_source.to_path_buf()];
    while let Some(chandler_folder) = chandler_stack.pop() {
        let Ok(chandler_entries) = fs::read_dir(&chandler_folder) else {
            continue;
        };
        for chandler_entry in chandler_entries.flatten() {
            let chandler_path = chandler_entry.path();
            if chandler_path.is_dir() {
                chandler_stack.push(chandler_path);
            } else if chandler_path
                .file_name()
                .and_then(|chandler_value| chandler_value.to_str())
                .is_some_and(|chandler_value| {
                    chandler_value.eq_ignore_ascii_case(chandler_project_name)
                })
            {
                return Ok(Some(chandler_path));
            }
        }
    }
    Ok(None)
}

pub(super) fn chandler_assembly_copy(
    chandler_root: &Path,
    chandler_source: &Path,
) -> Result<Option<String>, ChandlerWorldFailure> {
    if !chandler_source.is_dir() {
        return Ok(None);
    }
    let Some(chandler_built_folder) = chandler_assembly_find(chandler_source) else {
        return Ok(None);
    };
    let chandler_target_folder = chandler_root.join(CHANDLER_LIBRARY_FOLDER);
    fs::create_dir_all(&chandler_target_folder).map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })?;
    let chandler_entries = fs::read_dir(&chandler_built_folder).map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })?;
    for chandler_entry in chandler_entries.flatten() {
        let chandler_source_file = chandler_entry.path();
        if !chandler_source_file.is_file() {
            continue;
        }
        let Some(chandler_file_name) = chandler_source_file.file_name() else {
            continue;
        };
        let chandler_target_file = chandler_target_folder.join(chandler_file_name);
        fs::copy(&chandler_source_file, &chandler_target_file).map_err(|chandler_error| {
            ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
        })?;
    }
    Ok(Some(chandler_target_folder.to_string_lossy().into_owned()))
}

pub(super) fn chandler_folder_remove(chandler_folder: &Path) -> Result<(), ChandlerWorldFailure> {
    if !chandler_folder.exists() {
        return Ok(());
    }
    let mut chandler_stack = vec![chandler_folder.to_path_buf()];
    while let Some(chandler_current) = chandler_stack.pop() {
        let Ok(chandler_entries) = fs::read_dir(&chandler_current) else {
            continue;
        };
        for chandler_entry in chandler_entries.flatten() {
            let chandler_path = chandler_entry.path();
            if chandler_path.is_dir() {
                chandler_stack.push(chandler_path);
            } else if let Ok(chandler_metadata) = fs::metadata(&chandler_path) {
                let mut chandler_permissions = chandler_metadata.permissions();
                if chandler_permissions.readonly() {
                    chandler_permissions.set_readonly(false);
                    let _ = fs::set_permissions(&chandler_path, chandler_permissions);
                }
            }
        }
    }
    fs::remove_dir_all(chandler_folder).map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })
}

fn chandler_assembly_find(chandler_source: &Path) -> Option<PathBuf> {
    let mut chandler_candidates: Vec<(bool, SystemTime, PathBuf)> = Vec::new();
    let mut chandler_stack = vec![chandler_source.to_path_buf()];
    while let Some(chandler_folder) = chandler_stack.pop() {
        let Ok(chandler_entries) = fs::read_dir(&chandler_folder) else {
            continue;
        };
        for chandler_entry in chandler_entries.flatten() {
            let chandler_path = chandler_entry.path();
            if chandler_path.is_dir() {
                chandler_stack.push(chandler_path);
                continue;
            }
            let chandler_name_flag = chandler_path
                .file_name()
                .and_then(|chandler_value| chandler_value.to_str())
                .is_some_and(|chandler_value| {
                    chandler_value.eq_ignore_ascii_case(CHANDLER_FLYLEAF_LIBRARY)
                });
            if !chandler_name_flag {
                continue;
            }
            let chandler_lower_path = chandler_path.to_string_lossy().to_ascii_lowercase();
            if !chandler_lower_path.contains("\\bin\\")
                || !chandler_lower_path.contains("\\release\\")
            {
                continue;
            }
            let chandler_preferred_flag = chandler_lower_path.contains("net10.0-windows");
            let chandler_modified_time = fs::metadata(&chandler_path)
                .and_then(|chandler_metadata| chandler_metadata.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            chandler_candidates.push((
                chandler_preferred_flag,
                chandler_modified_time,
                chandler_path,
            ));
        }
    }
    chandler_candidates.sort_by(|chandler_first_item, chandler_second_item| {
        chandler_second_item
            .0
            .cmp(&chandler_first_item.0)
            .then_with(|| chandler_second_item.1.cmp(&chandler_first_item.1))
    });
    chandler_candidates
        .into_iter()
        .next()
        .and_then(|(_, _, chandler_path)| chandler_path.parent().map(Path::to_path_buf))
}
