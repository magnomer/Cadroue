use crate::{
    mintage::MintageEntrance,
    preference::{PreferenceEntrance, PreferenceWorkspaceGuard},
};
use cadroue_infrastructure::depot::contract::{DepotWorldFailure, DepotWorldPort};
use cadroue_infrastructure::mintage::contract::MintageWorldPort;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const DEPOT_RETRY_LIMIT: usize = 5;
const DEPOT_RETRY_DELAY: Duration = Duration::from_millis(200);
const DEPOT_FILE_NAME: &str = "depot.queue";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileExW(depot_source: *const u16, depot_target: *const u16, depot_flag: u32) -> i32;
}

pub struct DepotEntrance {
    depot_preference: Arc<PreferenceEntrance>,
}

impl DepotEntrance {
    pub(crate) fn depot_entrance_create(depot_preference: Arc<PreferenceEntrance>) -> Self {
        Self { depot_preference }
    }

    fn depot_guard_claim(&self) -> Result<PreferenceWorkspaceGuard<'_>, DepotWorldFailure> {
        self.depot_preference
            .preference_workspace_claim()
            .map_err(|_| DepotWorldFailure::DepotUnavailability)
    }
}

impl DepotWorldPort for DepotEntrance {
    fn depot_number_create(&self) -> Result<[u8; 16], DepotWorldFailure> {
        depot_number_create()
    }

    fn depot_snapshot_read(&self) -> Result<Option<Vec<u8>>, DepotWorldFailure> {
        let depot_guard = self.depot_guard_claim()?;
        depot_file_read(depot_guard.preference_root_read())
    }

    fn depot_snapshot_create(&self, depot_bytes: &[u8]) -> Result<(), DepotWorldFailure> {
        let depot_guard = self.depot_guard_claim()?;
        let depot_root = depot_guard.preference_root_read();
        if depot_file_read(depot_root)?.is_some() {
            return Err(DepotWorldFailure::DepotConflict);
        }
        depot_snapshot_write(depot_root, None, depot_bytes)
    }

    fn depot_snapshot_replace(
        &self,
        depot_expected_bytes: &[u8],
        depot_candidate: &[u8],
    ) -> Result<(), DepotWorldFailure> {
        let depot_guard = self.depot_guard_claim()?;
        let depot_root = depot_guard.preference_root_read();
        let depot_current =
            depot_file_read(depot_root)?.ok_or(DepotWorldFailure::DepotCorruption)?;
        if depot_current.as_slice() != depot_expected_bytes {
            return Err(DepotWorldFailure::DepotConflict);
        }
        depot_snapshot_write(depot_root, Some(depot_expected_bytes), depot_candidate)
    }

    fn depot_file_exist(&self, depot_path: &str) -> bool {
        fs::metadata(depot_path).is_ok_and(|depot_metadata| depot_metadata.is_file())
    }

    fn depot_file_measure(&self, depot_path: &str) -> Option<u64> {
        fs::metadata(depot_path)
            .ok()
            .filter(|depot_metadata| depot_metadata.is_file())
            .map(|depot_metadata| depot_metadata.len())
    }

    fn depot_folder_prepare(&self, depot_folder: &str) -> Result<(), String> {
        fs::create_dir_all(depot_folder).map_err(|depot_error| depot_error.to_string())
    }

    fn depot_folder_claim(&self, depot_folder: &str) -> Result<(), String> {
        fs::create_dir(depot_folder).map_err(|depot_error| depot_error.to_string())
    }

    fn depot_file_claim(&self, depot_path: &str) -> Result<bool, String> {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(depot_path)
        {
            Ok(_) => Ok(true),
            Err(depot_error) if depot_error.kind() == ErrorKind::AlreadyExists => Ok(false),
            Err(depot_error) => Err(depot_error.to_string()),
        }
    }

    fn depot_file_write(&self, depot_path: &str, depot_bytes: &[u8]) -> Result<(), String> {
        File::create_new(depot_path)
            .and_then(|mut depot_file| depot_file.write_all(depot_bytes))
            .map_err(|depot_error| depot_error.to_string())
    }

    fn depot_file_copy(&self, depot_source: &str, depot_target: &str) -> Result<(), String> {
        fs::copy(depot_source, depot_target)
            .map(|_| ())
            .map_err(|depot_error| depot_error.to_string())
    }

    fn depot_file_move(
        &self,
        depot_source: &str,
        depot_target: &str,
        depot_replacement: bool,
    ) -> Result<(), String> {
        if depot_replacement {
            return depot_retry_run(|| fs::rename(depot_source, depot_target))
                .map_err(|depot_error| depot_error.to_string());
        }
        depot_link_move(depot_source, depot_target)
    }

    fn depot_file_remove(&self, depot_path: &str) -> Result<(), String> {
        match depot_retry_run(|| fs::remove_file(depot_path)) {
            Ok(()) => Ok(()),
            Err(depot_error) if depot_error.kind() == ErrorKind::NotFound => Ok(()),
            Err(depot_error) => Err(depot_error.to_string()),
        }
    }

    fn depot_folder_clear(&self, depot_folder: &str) -> Result<(), String> {
        match depot_retry_run(|| fs::remove_dir_all(depot_folder)) {
            Ok(()) => Ok(()),
            Err(depot_error) if depot_error.kind() == ErrorKind::NotFound => Ok(()),
            Err(depot_error) => Err(depot_error.to_string()),
        }
    }
}

fn depot_number_create() -> Result<[u8; 16], DepotWorldFailure> {
    MintageEntrance
        .mintage_bytes_read()
        .ok()
        .filter(|depot_number| *depot_number != [0; 16])
        .ok_or(DepotWorldFailure::DepotUnavailability)
}

fn depot_file_read(depot_root: &Path) -> Result<Option<Vec<u8>>, DepotWorldFailure> {
    match fs::read(depot_root.join(DEPOT_FILE_NAME)) {
        Ok(depot_bytes) => Ok(Some(depot_bytes)),
        Err(depot_error) if depot_error.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(DepotWorldFailure::DepotUnavailability),
    }
}

fn depot_snapshot_write(
    depot_root: &Path,
    depot_expected_bytes: Option<&[u8]>,
    depot_candidate: &[u8],
) -> Result<(), DepotWorldFailure> {
    let depot_number = u128::from_le_bytes(depot_number_create()?);
    let depot_temporary_path = depot_root.join(format!("depot-{depot_number:032x}.tmp"));
    depot_temporary_write(&depot_temporary_path, depot_candidate)?;
    let depot_path = depot_root.join(DEPOT_FILE_NAME);
    if depot_file_replace(
        &depot_temporary_path,
        &depot_path,
        depot_expected_bytes.is_some(),
    ) {
        return Ok(());
    }
    let depot_buffer =
        depot_file_read(depot_root).map_err(|_| DepotWorldFailure::DepotUncertainty)?;
    if depot_buffer.as_deref() == Some(depot_candidate) {
        return Ok(());
    }
    let _ = fs::remove_file(&depot_temporary_path);
    if depot_buffer.as_deref() == depot_expected_bytes {
        return Err(DepotWorldFailure::DepotUnavailability);
    }
    Err(DepotWorldFailure::DepotUncertainty)
}

fn depot_temporary_write(
    depot_path: &Path,
    depot_candidate: &[u8],
) -> Result<(), DepotWorldFailure> {
    let mut depot_file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .open(depot_path)
        .map_err(|_| DepotWorldFailure::DepotUnavailability)?;
    let depot_result = depot_file
        .write_all(depot_candidate)
        .and_then(|_| depot_file.sync_all());
    drop(depot_file);
    if depot_result.is_err() {
        let _ = fs::remove_file(depot_path);
        return Err(DepotWorldFailure::DepotUnavailability);
    }
    Ok(())
}

fn depot_file_replace(depot_source: &Path, depot_target: &Path, depot_replacement: bool) -> bool {
    let depot_source: Vec<u16> = depot_source.as_os_str().encode_wide().chain([0]).collect();
    let depot_target: Vec<u16> = depot_target.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        MoveFileExW(
            depot_source.as_ptr(),
            depot_target.as_ptr(),
            8 | u32::from(depot_replacement),
        ) != 0
    }
}

fn depot_link_move(depot_source: &str, depot_target: &str) -> Result<(), String> {
    match depot_retry_run(|| fs::hard_link(depot_source, depot_target)) {
        Ok(()) => depot_source_remove(depot_source, depot_target),
        Err(depot_error) if depot_error.kind() == ErrorKind::AlreadyExists => {
            Err(String::from("depot target path already exists"))
        }
        Err(depot_error) if depot_cross_check(&depot_error) => {
            depot_copy_move(depot_source, depot_target)
        }
        Err(depot_error) => Err(depot_error.to_string()),
    }
}

fn depot_copy_move(depot_source: &str, depot_target: &str) -> Result<(), String> {
    let mut depot_input =
        File::open(depot_source).map_err(|depot_error| depot_error.to_string())?;
    let mut depot_output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(depot_target)
        .map_err(|depot_error| {
            if depot_error.kind() == ErrorKind::AlreadyExists {
                String::from("depot target path already exists")
            } else {
                depot_error.to_string()
            }
        })?;
    if let Err(depot_error) =
        io::copy(&mut depot_input, &mut depot_output).and_then(|_| depot_output.sync_all())
    {
        drop(depot_output);
        let _ = depot_retry_run(|| fs::remove_file(depot_target));
        return Err(depot_error.to_string());
    }
    drop(depot_output);
    drop(depot_input);
    depot_source_remove(depot_source, depot_target)
}

fn depot_source_remove(depot_source: &str, depot_target: &str) -> Result<(), String> {
    match depot_retry_run(|| fs::remove_file(depot_source)) {
        Ok(()) => Ok(()),
        Err(depot_error) if depot_error.kind() == ErrorKind::NotFound => Ok(()),
        Err(depot_error) => {
            let _ = depot_retry_run(|| fs::remove_file(depot_target));
            Err(depot_error.to_string())
        }
    }
}

fn depot_retry_run<Output>(
    mut depot_operation: impl FnMut() -> io::Result<Output>,
) -> io::Result<Output> {
    let mut depot_attempt = 0usize;
    loop {
        match depot_operation() {
            Ok(depot_output) => return Ok(depot_output),
            Err(depot_error)
                if depot_attempt + 1 < DEPOT_RETRY_LIMIT
                    && depot_contention_check(&depot_error) =>
            {
                depot_attempt += 1;
                thread::sleep(DEPOT_RETRY_DELAY);
            }
            Err(depot_error) => return Err(depot_error),
        }
    }
}

fn depot_contention_check(depot_error: &io::Error) -> bool {
    depot_error.kind() == ErrorKind::PermissionDenied
        || matches!(depot_error.raw_os_error(), Some(5 | 32 | 33))
}

fn depot_cross_check(depot_error: &io::Error) -> bool {
    matches!(
        depot_error.kind(),
        ErrorKind::CrossesDevices | ErrorKind::Unsupported
    ) || matches!(depot_error.raw_os_error(), Some(1 | 17 | 50))
}
