use crate::{
    mintage::MintageEntrance,
    preference::{PreferenceEntrance, PreferenceWorkspaceGuard},
};
use cadroue_infrastructure::mintage::contract::MintageWorldPort;
use cadroue_infrastructure::spectrum::contract::{
    SpectrumWorldFailure, SpectrumWorldFile, SpectrumWorldPort, SpectrumWorldState,
};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const SPECTRUM_FOLDER_NAME: &str = "palettes";
const SPECTRUM_HIDDEN_FILE: &str = ".hidden.json";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileExW(
        spectrum_source: *const u16,
        spectrum_target: *const u16,
        spectrum_flag: u32,
    ) -> i32;
}

pub struct SpectrumEntrance {
    spectrum_preference: Arc<PreferenceEntrance>,
}

impl SpectrumEntrance {
    pub(crate) fn spectrum_entrance_create(spectrum_preference: Arc<PreferenceEntrance>) -> Self {
        Self {
            spectrum_preference,
        }
    }

    fn spectrum_guard_claim(&self) -> Result<PreferenceWorkspaceGuard<'_>, SpectrumWorldFailure> {
        self.spectrum_preference
            .preference_workspace_claim()
            .map_err(|_| SpectrumWorldFailure::SpectrumWorldUnavailability)
    }
}

impl SpectrumWorldPort for SpectrumEntrance {
    fn spectrum_state_read(&self) -> Result<SpectrumWorldState, SpectrumWorldFailure> {
        let spectrum_guard = self.spectrum_guard_claim()?;
        let spectrum_folder = spectrum_guard
            .preference_root_read()
            .join(SPECTRUM_FOLDER_NAME);
        let spectrum_hidden_bytes = fs::read(spectrum_folder.join(SPECTRUM_HIDDEN_FILE)).ok();

        let mut spectrum_paths = Vec::new();
        if let Ok(spectrum_entries) = fs::read_dir(&spectrum_folder) {
            for spectrum_entry in spectrum_entries.flatten() {
                let spectrum_path = spectrum_entry.path();
                if !spectrum_path.is_file() {
                    continue;
                }
                let Some(spectrum_name) = spectrum_path
                    .file_name()
                    .and_then(|spectrum_value| spectrum_value.to_str())
                else {
                    continue;
                };
                if spectrum_name.eq_ignore_ascii_case(SPECTRUM_HIDDEN_FILE) {
                    continue;
                }
                let spectrum_json_flag = spectrum_path
                    .extension()
                    .and_then(|spectrum_value| spectrum_value.to_str())
                    .is_some_and(|spectrum_value| spectrum_value.eq_ignore_ascii_case("json"));
                if spectrum_json_flag {
                    spectrum_paths.push(spectrum_path);
                }
            }
        }
        spectrum_paths.sort_by(|spectrum_first_path, spectrum_second_path| {
            spectrum_first_path
                .to_string_lossy()
                .cmp(&spectrum_second_path.to_string_lossy())
        });

        let mut spectrum_file_list = Vec::new();
        for spectrum_path in spectrum_paths {
            let Ok(spectrum_file_bytes) = fs::read(&spectrum_path) else {
                continue;
            };
            spectrum_file_list.push(SpectrumWorldFile {
                spectrum_file_path: spectrum_path.to_string_lossy().into_owned(),
                spectrum_file_bytes,
            });
        }

        Ok(SpectrumWorldState {
            spectrum_state_folder: spectrum_folder.to_string_lossy().into_owned(),
            spectrum_hidden_bytes,
            spectrum_file_list,
        })
    }

    fn spectrum_file_read(&self, spectrum_path: &str) -> Result<Vec<u8>, SpectrumWorldFailure> {
        fs::read(spectrum_path).map_err(|spectrum_error| {
            SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
        })
    }

    fn spectrum_file_import(
        &self,
        spectrum_source: &str,
        spectrum_file_name: &str,
    ) -> Result<String, SpectrumWorldFailure> {
        let spectrum_guard = self.spectrum_guard_claim()?;
        let spectrum_folder = spectrum_guard
            .preference_root_read()
            .join(SPECTRUM_FOLDER_NAME);
        let spectrum_source_path =
            std::path::absolute(spectrum_source).map_err(|spectrum_error| {
                SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
            })?;
        let spectrum_folder_path =
            std::path::absolute(&spectrum_folder).map_err(|spectrum_error| {
                SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
            })?;

        if spectrum_inside_check(&spectrum_source_path, &spectrum_folder_path) {
            return Ok(spectrum_source_path.to_string_lossy().into_owned());
        }

        fs::create_dir_all(&spectrum_folder).map_err(|spectrum_error| {
            SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
        })?;
        let spectrum_target = spectrum_vacant_resolve(&spectrum_folder, spectrum_file_name);
        fs::copy(&spectrum_source_path, &spectrum_target).map_err(|spectrum_error| {
            SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
        })?;
        Ok(spectrum_target.to_string_lossy().into_owned())
    }

    fn spectrum_file_write(
        &self,
        spectrum_target: &str,
        spectrum_bytes: &[u8],
    ) -> Result<(), SpectrumWorldFailure> {
        spectrum_atomic_write(Path::new(spectrum_target), spectrum_bytes)
    }

    fn spectrum_hidden_write(&self, spectrum_bytes: &[u8]) -> Result<(), SpectrumWorldFailure> {
        let spectrum_guard = self.spectrum_guard_claim()?;
        let spectrum_path = spectrum_guard
            .preference_root_read()
            .join(SPECTRUM_FOLDER_NAME)
            .join(SPECTRUM_HIDDEN_FILE);
        spectrum_atomic_write(&spectrum_path, spectrum_bytes)
    }

    fn spectrum_file_remove(&self, spectrum_path: &str) -> Result<(), SpectrumWorldFailure> {
        match fs::remove_file(spectrum_path) {
            Ok(()) => Ok(()),
            Err(spectrum_error) if spectrum_error.kind() == ErrorKind::NotFound => Ok(()),
            Err(spectrum_error) => Err(SpectrumWorldFailure::SpectrumWorldStorage(
                spectrum_error.to_string(),
            )),
        }
    }
}

fn spectrum_inside_check(spectrum_source: &Path, spectrum_folder: &Path) -> bool {
    let spectrum_json_flag = spectrum_source
        .extension()
        .and_then(|spectrum_value| spectrum_value.to_str())
        .is_some_and(|spectrum_value| spectrum_value.eq_ignore_ascii_case("json"));
    if !spectrum_json_flag {
        return false;
    }
    let Some(spectrum_parent) = spectrum_source.parent() else {
        return false;
    };
    spectrum_parent
        .to_string_lossy()
        .eq_ignore_ascii_case(&spectrum_folder.to_string_lossy())
}

fn spectrum_vacant_resolve(spectrum_folder: &Path, spectrum_file_name: &str) -> PathBuf {
    let spectrum_base_path = spectrum_folder.join(spectrum_file_name);
    if !spectrum_base_path.exists() {
        return spectrum_base_path;
    }
    let spectrum_stem = spectrum_base_path
        .file_stem()
        .and_then(|spectrum_value| spectrum_value.to_str())
        .unwrap_or("palette");
    let spectrum_extension = spectrum_base_path
        .extension()
        .and_then(|spectrum_value| spectrum_value.to_str())
        .unwrap_or("json");
    let mut spectrum_suffix = 2usize;
    loop {
        let spectrum_candidate = spectrum_folder.join(format!(
            "{spectrum_stem} {spectrum_suffix}.{spectrum_extension}"
        ));
        if !spectrum_candidate.exists() {
            return spectrum_candidate;
        }
        spectrum_suffix += 1;
    }
}

fn spectrum_atomic_write(
    spectrum_target: &Path,
    spectrum_bytes: &[u8],
) -> Result<(), SpectrumWorldFailure> {
    let Some(spectrum_parent) = spectrum_target.parent() else {
        return Err(SpectrumWorldFailure::SpectrumWorldStorage(String::from(
            "spectrum target has no parent folder",
        )));
    };
    if !spectrum_parent.as_os_str().is_empty() {
        fs::create_dir_all(spectrum_parent).map_err(|spectrum_error| {
            SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
        })?;
    }
    let spectrum_number = MintageEntrance
        .mintage_bytes_read()
        .map(u128::from_le_bytes)
        .map_err(|_| SpectrumWorldFailure::SpectrumWorldUnavailability)?;
    let spectrum_temporary_path =
        spectrum_parent.join(format!("spectrum-{spectrum_number:032x}.tmp"));
    spectrum_temporary_write(&spectrum_temporary_path, spectrum_bytes)?;
    if spectrum_file_replace(&spectrum_temporary_path, spectrum_target) {
        return Ok(());
    }
    let _ = fs::remove_file(&spectrum_temporary_path);
    Err(SpectrumWorldFailure::SpectrumWorldStorage(String::from(
        "spectrum file replace failed",
    )))
}

fn spectrum_temporary_write(
    spectrum_path: &Path,
    spectrum_bytes: &[u8],
) -> Result<(), SpectrumWorldFailure> {
    let mut spectrum_file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .open(spectrum_path)
        .map_err(|spectrum_error| {
            SpectrumWorldFailure::SpectrumWorldStorage(spectrum_error.to_string())
        })?;
    let spectrum_result = spectrum_file
        .write_all(spectrum_bytes)
        .and_then(|_| spectrum_file.sync_all());
    drop(spectrum_file);
    if let Err(spectrum_error) = spectrum_result {
        let _ = fs::remove_file(spectrum_path);
        return Err(SpectrumWorldFailure::SpectrumWorldStorage(
            spectrum_error.to_string(),
        ));
    }
    Ok(())
}

fn spectrum_file_replace(spectrum_source: &Path, spectrum_target: &Path) -> bool {
    let spectrum_source: Vec<u16> = spectrum_source
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let spectrum_target: Vec<u16> = spectrum_target
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    unsafe { MoveFileExW(spectrum_source.as_ptr(), spectrum_target.as_ptr(), 9) != 0 }
}
