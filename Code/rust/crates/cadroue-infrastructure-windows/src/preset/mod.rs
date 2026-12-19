mod native;

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::preset::contract::{PresetFilePort, PresetFileRefusal};

const PRESET_HOLD_ATTEMPTS: u32 = 20;
const PRESET_HOLD_DELAY: u64 = 25;
const PRESET_RETRY_ATTEMPTS: u32 = 5;
const PRESET_RETRY_DELAY: u64 = 20;
const PRESET_TEMP_ATTEMPTS: u32 = 64;

static PRESET_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct PresetHold {
    preset_hold_file: File,
}

impl Drop for PresetHold {
    fn drop(&mut self) {
        let _ = self.preset_hold_file.unlock();
    }
}

pub struct PresetEntrance;

impl PresetFilePort for PresetEntrance {
    fn preset_path_read(&self, preset_store_name: &str) -> Result<String, PresetFileRefusal> {
        let preset_root = std::env::var("LOCALAPPDATA").map_err(|preset_error| {
            PresetFileRefusal::PresetFileFailure(preset_error.to_string())
        })?;
        let preset_folder = Path::new(&preset_root);
        if preset_root.trim().is_empty() || !preset_folder.is_absolute() {
            return Err(PresetFileRefusal::PresetFileFailure(
                "invalid preset collection location".into(),
            ));
        }
        let preset_target = preset_folder.join("Cadroue").join(preset_store_name);
        Ok(preset_target.to_string_lossy().into_owned())
    }

    fn preset_native_read(&self) -> &'static [(&'static str, &'static str)] {
        native::PRESET_NATIVE_FILES
    }

    fn preset_collection_read(
        &self,
        preset_path: &str,
    ) -> Result<Option<String>, PresetFileRefusal> {
        preset_optional_read(preset_target_resolve(preset_path)?)
    }

    fn preset_collection_update(
        &self,
        preset_path: &str,
        preset_operation: &mut dyn FnMut(Option<String>) -> Option<String>,
    ) -> Result<(), PresetFileRefusal> {
        let preset_target = preset_target_resolve(preset_path)?;
        preset_parent_create(preset_target)?;
        let _preset_hold = preset_hold_claim(preset_target)?;
        let preset_body = preset_optional_read(preset_target)?;
        let Some(preset_next_content) = preset_operation(preset_body) else {
            return Ok(());
        };
        preset_atomic_write(preset_target, &preset_next_content)
    }

    fn preset_file_read(&self, preset_path: &str) -> Result<String, PresetFileRefusal> {
        preset_content_read(Path::new(preset_path))
    }

    fn preset_file_write(
        &self,
        preset_path: &str,
        preset_content: &str,
        preset_store_path: &str,
    ) -> Result<(), PresetFileRefusal> {
        let preset_target = Path::new(preset_path);
        preset_parent_create(preset_target)?;
        let preset_store = Path::new(preset_store_path);
        if preset_path_compare(preset_target, preset_store)? {
            return Err(PresetFileRefusal::PresetFileFailure(
                "Choose a different file. This file stores the preset catalogue.".into(),
            ));
        }
        preset_atomic_write(preset_target, preset_content)
    }
}

fn preset_path_compare(
    preset_target: &Path,
    preset_store: &Path,
) -> Result<bool, PresetFileRefusal> {
    if let (Some(preset_parent), Some(preset_folder)) =
        (preset_target.parent(), preset_store.parent())
        && preset_target.file_name().is_some_and(|preset_name| {
            preset_store.file_name().is_some_and(|preset_store_name| {
                preset_name.eq_ignore_ascii_case(preset_store_name)
            })
        })
        && preset_folder.try_exists().map_err(preset_refusal_build)?
        && preset_parent.canonicalize().map_err(preset_refusal_build)?
            == preset_folder.canonicalize().map_err(preset_refusal_build)?
    {
        return Ok(true);
    }
    if !preset_target.try_exists().map_err(preset_refusal_build)?
        || !preset_store.try_exists().map_err(preset_refusal_build)?
    {
        return Ok(false);
    }
    Ok(preset_target.canonicalize().map_err(preset_refusal_build)?
        == preset_store.canonicalize().map_err(preset_refusal_build)?)
}

fn preset_target_resolve(preset_path: &str) -> Result<&Path, PresetFileRefusal> {
    let preset_target = Path::new(preset_path);
    if !preset_target.is_absolute() || preset_target.file_name().is_none() {
        return Err(PresetFileRefusal::PresetFileFailure(
            "expected an absolute preset collection file path".into(),
        ));
    }
    Ok(preset_target)
}

fn preset_parent_create(preset_target: &Path) -> Result<(), PresetFileRefusal> {
    if let Some(preset_parent) = preset_target
        .parent()
        .filter(|preset_folder| !preset_folder.as_os_str().is_empty())
    {
        fs::create_dir_all(preset_parent).map_err(preset_refusal_build)?;
    }
    Ok(())
}

fn preset_optional_read(preset_target: &Path) -> Result<Option<String>, PresetFileRefusal> {
    match preset_content_read(preset_target) {
        Ok(preset_content) => Ok(Some(preset_content)),
        Err(PresetFileRefusal::PresetFileAbsence) => Ok(None),
        Err(preset_refusal) => Err(preset_refusal),
    }
}

fn preset_content_read(preset_target: &Path) -> Result<String, PresetFileRefusal> {
    let mut preset_retry_attempt = 0;
    loop {
        match fs::read_to_string(preset_target) {
            Ok(preset_content) => return Ok(preset_content),
            Err(preset_error)
                if preset_sharing_check(&preset_error)
                    && preset_retry_attempt + 1 < PRESET_RETRY_ATTEMPTS =>
            {
                preset_retry_attempt += 1;
                thread::sleep(Duration::from_millis(PRESET_RETRY_DELAY));
            }
            Err(preset_error) => return Err(preset_refusal_build(preset_error)),
        }
    }
}

fn preset_atomic_write(
    preset_target: &Path,
    preset_content: &str,
) -> Result<(), PresetFileRefusal> {
    let (preset_temp_path, mut preset_temp_file) = preset_temp_create(preset_target)?;
    let preset_write_result = preset_temp_file
        .write_all(preset_content.as_bytes())
        .and_then(|()| preset_temp_file.sync_all());
    drop(preset_temp_file);
    if let Err(preset_error) = preset_write_result {
        let _ = fs::remove_file(&preset_temp_path);
        return Err(preset_refusal_build(preset_error));
    }
    if let Err(preset_refusal) = preset_rename_run(&preset_temp_path, preset_target) {
        let _ = fs::remove_file(&preset_temp_path);
        return Err(preset_refusal);
    }
    Ok(())
}

fn preset_temp_create(preset_target: &Path) -> Result<(PathBuf, File), PresetFileRefusal> {
    for _ in 0..PRESET_TEMP_ATTEMPTS {
        let preset_temp_path = preset_temp_build(preset_target);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&preset_temp_path)
        {
            Ok(preset_temp_file) => return Ok((preset_temp_path, preset_temp_file)),
            Err(preset_error) if preset_error.kind() == ErrorKind::AlreadyExists => continue,
            Err(preset_error) => return Err(preset_refusal_build(preset_error)),
        }
    }
    Err(PresetFileRefusal::PresetFileBlockage)
}

fn preset_rename_run(
    preset_temp_path: &Path,
    preset_target: &Path,
) -> Result<(), PresetFileRefusal> {
    let mut preset_retry_attempt = 0;
    loop {
        match fs::rename(preset_temp_path, preset_target) {
            Ok(()) => return Ok(()),
            Err(preset_error)
                if preset_sharing_check(&preset_error)
                    && preset_retry_attempt + 1 < PRESET_RETRY_ATTEMPTS =>
            {
                preset_retry_attempt += 1;
                thread::sleep(Duration::from_millis(PRESET_RETRY_DELAY));
            }
            Err(preset_error) => return Err(preset_refusal_build(preset_error)),
        }
    }
}

fn preset_temp_build(preset_target: &Path) -> PathBuf {
    let preset_sequence = PRESET_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut preset_buffer = preset_target.as_os_str().to_os_string();
    preset_buffer.push(format!(".tmp.{}.{preset_sequence}", std::process::id()));
    PathBuf::from(preset_buffer)
}

fn preset_hold_claim(preset_target: &Path) -> Result<PresetHold, PresetFileRefusal> {
    let mut preset_hold_buffer = preset_target.as_os_str().to_os_string();
    preset_hold_buffer.push(".lock");
    let preset_hold_path = PathBuf::from(preset_hold_buffer);
    for _ in 0..PRESET_HOLD_ATTEMPTS {
        let preset_hold_file = match OpenOptions::new()
            .create(true)
            .write(true)
            .open(&preset_hold_path)
        {
            Ok(preset_file) => preset_file,
            Err(preset_error) if preset_sharing_check(&preset_error) => {
                thread::sleep(Duration::from_millis(PRESET_HOLD_DELAY));
                continue;
            }
            Err(preset_error) => return Err(preset_refusal_build(preset_error)),
        };
        match preset_hold_file.try_lock() {
            Ok(()) => return Ok(PresetHold { preset_hold_file }),
            Err(TryLockError::WouldBlock) => {
                thread::sleep(Duration::from_millis(PRESET_HOLD_DELAY));
            }
            Err(TryLockError::Error(preset_error)) if preset_sharing_check(&preset_error) => {
                thread::sleep(Duration::from_millis(PRESET_HOLD_DELAY));
            }
            Err(TryLockError::Error(preset_error)) => {
                return Err(preset_refusal_build(preset_error));
            }
        }
    }
    Err(PresetFileRefusal::PresetFileBlockage)
}

fn preset_sharing_check(preset_error: &std::io::Error) -> bool {
    preset_error.kind() == ErrorKind::PermissionDenied
        || matches!(preset_error.raw_os_error(), Some(5 | 32 | 33))
}

fn preset_refusal_build(preset_error: std::io::Error) -> PresetFileRefusal {
    match preset_error.kind() {
        ErrorKind::NotFound => PresetFileRefusal::PresetFileAbsence,
        ErrorKind::InvalidData => PresetFileRefusal::PresetFileMalformation,
        _ => PresetFileRefusal::PresetFileFailure(preset_error.to_string()),
    }
}
