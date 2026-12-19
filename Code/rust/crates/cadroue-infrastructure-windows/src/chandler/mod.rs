mod binding;
mod process;
mod storage;
mod transfer;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use cadroue_infrastructure::chandler::contract::{
    ChandlerWorldFailure, ChandlerWorldMode, ChandlerWorldPort,
};

use crate::preference::PreferenceEntrance;

const CHANDLER_FLYLEAF_FOLDER: &str = "local-flyleaf";
const CHANDLER_SYSTEM_FOLDER: &str = "local-mpv";
const CHANDLER_LIBRARY_FOLDER: &str = "runtime";
const CHANDLER_FLYLEAF_LIBRARY: &str = "FlyleafLib.dll";
const CHANDLER_FLYLEAF_LIST: &str = "FlyleafLib.deps.json";
const CHANDLER_SYSTEM_LIBRARY: &str = "libmpv-2.dll";
const CHANDLER_PROJECT_NAME: &str = "FlyleafLib.csproj";

pub struct ChandlerEntrance {
    chandler_preference: Arc<PreferenceEntrance>,
}

impl ChandlerEntrance {
    pub(crate) fn chandler_entrance_create(chandler_preference: Arc<PreferenceEntrance>) -> Self {
        Self {
            chandler_preference,
        }
    }

    fn chandler_base_read(&self) -> Result<PathBuf, ChandlerWorldFailure> {
        let chandler_guard = self
            .chandler_preference
            .preference_workspace_claim()
            .map_err(|_| {
                ChandlerWorldFailure::ChandlerWorldOccupancy(String::from("workspace unavailable"))
            })?;
        Ok(chandler_guard.preference_root_read().to_path_buf())
    }

    fn chandler_root_resolve(
        &self,
        chandler_mode: ChandlerWorldMode,
    ) -> Result<PathBuf, ChandlerWorldFailure> {
        let chandler_workspace = self.chandler_base_read()?;
        let chandler_leaf = match chandler_mode {
            ChandlerWorldMode::ChandlerWorldFlyleaf => CHANDLER_FLYLEAF_FOLDER,
            ChandlerWorldMode::ChandlerWorldSystem => CHANDLER_SYSTEM_FOLDER,
        };
        Ok(chandler_workspace.join(chandler_leaf))
    }
}

impl ChandlerWorldPort for ChandlerEntrance {
    fn chandler_root_read(
        &self,
        chandler_mode: ChandlerWorldMode,
    ) -> Result<String, ChandlerWorldFailure> {
        let chandler_root = self.chandler_root_resolve(chandler_mode)?;
        Ok(chandler_root.to_string_lossy().into_owned())
    }

    fn chandler_folder_prepare(
        &self,
        chandler_mode: ChandlerWorldMode,
    ) -> Result<String, ChandlerWorldFailure> {
        let chandler_root = self.chandler_root_resolve(chandler_mode)?;
        fs::create_dir_all(&chandler_root).map_err(|chandler_error| {
            ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
        })?;
        Ok(chandler_root.to_string_lossy().into_owned())
    }

    fn chandler_file_read(
        &self,
        chandler_path: &str,
    ) -> Result<Option<Vec<u8>>, ChandlerWorldFailure> {
        match fs::read(chandler_path) {
            Ok(chandler_bytes) => Ok(Some(chandler_bytes)),
            Err(chandler_error) if chandler_error.kind() == ErrorKind::NotFound => Ok(None),
            Err(chandler_error) => Err(ChandlerWorldFailure::ChandlerWorldOccupancy(
                chandler_error.to_string(),
            )),
        }
    }

    fn chandler_file_write(
        &self,
        chandler_path: &str,
        chandler_bytes: &[u8],
    ) -> Result<(), ChandlerWorldFailure> {
        storage::chandler_file_write(Path::new(chandler_path), chandler_bytes)
    }

    fn chandler_file_remove(&self, chandler_path: &str) -> Result<(), ChandlerWorldFailure> {
        match fs::remove_file(chandler_path) {
            Ok(()) => Ok(()),
            Err(chandler_error) if chandler_error.kind() == ErrorKind::NotFound => Ok(()),
            Err(chandler_error) => Err(ChandlerWorldFailure::ChandlerWorldOccupancy(
                chandler_error.to_string(),
            )),
        }
    }

    fn chandler_folder_validate(
        &self,
        chandler_mode: ChandlerWorldMode,
        chandler_folder: &str,
    ) -> Result<bool, ChandlerWorldFailure> {
        let chandler_path = Path::new(chandler_folder);
        match chandler_mode {
            ChandlerWorldMode::ChandlerWorldFlyleaf => {
                if !chandler_path.join(CHANDLER_FLYLEAF_LIBRARY).is_file()
                    || !chandler_path.join(CHANDLER_FLYLEAF_LIST).is_file()
                {
                    return Ok(false);
                }
                let chandler_target_folder = self
                    .chandler_root_resolve(ChandlerWorldMode::ChandlerWorldFlyleaf)?
                    .join(CHANDLER_LIBRARY_FOLDER);
                Ok(storage::chandler_flyleaf_check(
                    chandler_path,
                    &chandler_target_folder,
                ))
            }
            ChandlerWorldMode::ChandlerWorldSystem => {
                Ok(chandler_path.join(CHANDLER_SYSTEM_LIBRARY).is_file())
            }
        }
    }

    fn chandler_source_clone(
        &self,
        chandler_root: &str,
        chandler_source: &str,
        chandler_repository: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure> {
        process::chandler_source_clone(
            Path::new(chandler_root),
            Path::new(chandler_source),
            chandler_repository,
            chandler_cancellation,
        )
    }

    fn chandler_source_read(
        &self,
        chandler_source: &str,
    ) -> Result<Vec<String>, ChandlerWorldFailure> {
        storage::chandler_source_read(Path::new(chandler_source))
    }

    fn chandler_source_build(
        &self,
        chandler_source: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure> {
        let chandler_source_path = Path::new(chandler_source);
        let Some(chandler_project_path) =
            storage::chandler_project_find(chandler_source_path, CHANDLER_PROJECT_NAME)?
        else {
            return Err(ChandlerWorldFailure::ChandlerWorldLibrary(format!(
                "{CHANDLER_PROJECT_NAME} was not found."
            )));
        };
        process::chandler_source_build(
            chandler_source_path,
            &chandler_project_path,
            chandler_cancellation,
        )
    }

    fn chandler_assembly_copy(
        &self,
        chandler_root: &str,
        chandler_source: &str,
    ) -> Result<Option<String>, ChandlerWorldFailure> {
        storage::chandler_assembly_copy(Path::new(chandler_root), Path::new(chandler_source))
    }

    fn chandler_release_read(
        &self,
        chandler_address: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<Vec<u8>, ChandlerWorldFailure> {
        transfer::chandler_release_read(chandler_address, chandler_cancellation)
    }

    fn chandler_download_run(
        &self,
        chandler_address: &str,
        chandler_target: &str,
        chandler_progress: &dyn Fn(u64, Option<u64>),
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure> {
        transfer::chandler_download_run(
            chandler_address,
            Path::new(chandler_target),
            chandler_progress,
            chandler_cancellation,
        )
    }

    fn chandler_extract_run(
        &self,
        chandler_archive: &str,
        chandler_target: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure> {
        process::chandler_extract_run(
            Path::new(chandler_archive),
            Path::new(chandler_target),
            CHANDLER_SYSTEM_LIBRARY,
            chandler_cancellation,
        )
    }
}
