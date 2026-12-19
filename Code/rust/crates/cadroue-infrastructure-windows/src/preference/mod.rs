mod codec;
mod creation;
mod relocation;
mod storage;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use cadroue_infrastructure::preference::contract::PreferenceContract as _;
use cadroue_infrastructure::preference::contract::{
    PreferenceCleanRefusal, PreferenceData, PreferenceFileRefusal, PreferenceFolderObservation,
    PreferenceFolderReading, PreferenceMoveReading, PreferenceReadNotice, PreferenceStartReading,
    PreferenceState, PreferenceWorldPort, PremisesAction, PremisesSummary,
};

use self::codec::preference_content_parse;
use self::relocation::{
    preference_claim_convert, preference_content_build, preference_folder_move,
    preference_folder_remove, preference_hold_remove, preference_root_check,
};
use self::storage::{
    preference_atomic_write, preference_content_check, preference_failure_create,
    preference_folder_clear, preference_folder_prepare, preference_folder_resolve,
    preference_hold_claim, preference_number_read, preference_path_check,
};

const PREFERENCE_FILE_NAME: &str = "preferences.ini";
#[derive(Default)]
struct PreferenceInternalState {
    preference_revision: u64,
    preference_data: PreferenceData,
    preference_active_root: PathBuf,
    preference_active_number: Option<[[u32; 3]; 2]>,
}

pub(crate) struct PreferenceWorkspaceGuard<'operation> {
    preference_root: &'operation Path,
    _preference_hold_file: File,
    _preference_folder_list: Vec<File>,
    preference_guard: MutexGuard<'operation, PreferenceInternalState>,
}

impl PreferenceWorkspaceGuard<'_> {
    fn preference_folder_read(&self) -> PreferenceFolderObservation {
        let preference_effective_path = self.preference_root_read();
        let preference_default = self.preference_root.join("workspace");
        let preference_folder_reading = PreferenceFolderReading {
            preference_requested_root: self
                .preference_guard
                .preference_data
                .preference_workspace_folder
                .clone(),
            preference_workspace_default: preference_default.to_string_lossy().into_owned(),
            preference_effective_root: preference_effective_path.to_string_lossy().into_owned(),
            preference_apply_status: true,
            preference_default_status: preference_default.canonicalize().as_deref().ok()
                == Some(preference_effective_path),
        };
        PreferenceFolderObservation {
            preference_folder_reading,
        }
    }

    pub(crate) fn preference_root_read(&self) -> &Path {
        &self.preference_guard.preference_active_root
    }
}

pub struct PreferenceEntrance {
    preference_root: PathBuf,
    preference_state: Mutex<PreferenceInternalState>,
}

impl Default for PreferenceEntrance {
    fn default() -> Self {
        Self {
            preference_root: std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Cadroue"),
            preference_state: Mutex::default(),
        }
    }
}

impl PreferenceEntrance {
    pub(crate) fn preference_workspace_claim(
        &self,
    ) -> Result<PreferenceWorkspaceGuard<'_>, PreferenceCleanRefusal> {
        let preference_guard = self
            .preference_state
            .try_lock()
            .map_err(|_| preference_failure_create("workspace state unavailable"))?;
        self.preference_workspace_open(preference_guard, false)
    }

    fn preference_workspace_open<'operation>(
        &'operation self,
        mut preference_guard: MutexGuard<'operation, PreferenceInternalState>,
        preference_start_status: bool,
    ) -> Result<PreferenceWorkspaceGuard<'operation>, PreferenceCleanRefusal> {
        let preference_data = &preference_guard.preference_data;
        let preference_target = preference_folder_resolve(&self.preference_root, preference_data);
        let preference_initial_status = preference_guard.preference_active_number.is_none();
        if !preference_path_check(&preference_target)
            || (!preference_start_status && preference_initial_status)
        {
            return Err(preference_failure_create("workspace not applied"));
        }
        let preference_default_status = preference_data.preference_workspace_folder.is_empty();
        let (preference_active_path, preference_folder_list, preference_root_number) =
            preference_folder_prepare(
                &preference_target,
                preference_initial_status && preference_default_status,
            )
            .map_err(preference_failure_create)?;
        let preference_hold_file = preference_hold_claim(
            &preference_active_path,
            preference_initial_status && preference_default_status,
        )?;
        let (preference_saved_data, _) = self
            .preference_store_open()
            .map_err(PreferenceCleanRefusal::PreferenceCleanSetting)?;
        if preference_saved_data.preference_workspace_folder
            != preference_data.preference_workspace_folder
            || preference_target
                .canonicalize()
                .map_err(preference_failure_create)?
                != preference_active_path
        {
            return Err(preference_failure_create("workspace setting changed"));
        }
        let preference_active_number = [
            preference_root_number,
            preference_number_read(&preference_hold_file, true)
                .map_err(preference_failure_create)?,
        ];
        if preference_guard
            .preference_active_number
            .is_some_and(|preference_expected_number| {
                preference_expected_number != preference_active_number
            })
        {
            return Err(preference_failure_create("workspace replaced"));
        }
        preference_guard.preference_active_number = Some(preference_active_number);
        preference_guard.preference_active_root = preference_active_path;
        Ok(PreferenceWorkspaceGuard {
            preference_root: &self.preference_root,
            _preference_hold_file: preference_hold_file,
            _preference_folder_list: preference_folder_list,
            preference_guard,
        })
    }

    fn preference_store_open(
        &self,
    ) -> Result<(PreferenceData, Vec<PreferenceReadNotice>), PreferenceFileRefusal> {
        if !preference_path_check(&self.preference_root) {
            return Err(PreferenceFileRefusal::PreferenceFileActivation);
        }
        let preference_file = self.preference_root.join(PREFERENCE_FILE_NAME);
        let mut preference_notes = Vec::new();
        let preference_data = match fs::read_to_string(&preference_file) {
            Ok(preference_content) => {
                preference_content_check(&preference_content)?;
                let preference_default =
                    cadroue_infrastructure::preference::PreferenceEntrance::preference_default_read(
                    );
                preference_content_parse(
                    &preference_content,
                    preference_default,
                    &mut preference_notes,
                )
            }
            Err(preference_error)
                if preference_error.kind() == ErrorKind::NotFound
                    && fs::symlink_metadata(&preference_file).is_err_and(|preference_error| {
                        preference_error.kind() == ErrorKind::NotFound
                    }) =>
            {
                cadroue_infrastructure::preference::PreferenceEntrance::preference_default_read()
            }
            Err(preference_error) => {
                return Err(PreferenceFileRefusal::PreferenceFileFailure(
                    preference_error.to_string(),
                ));
            }
        };
        Ok((preference_data, preference_notes))
    }

    fn preference_store_load(
        &self,
    ) -> Result<
        (
            MutexGuard<'_, PreferenceInternalState>,
            Vec<PreferenceReadNotice>,
        ),
        PreferenceFileRefusal,
    > {
        let mut preference_guard = self
            .preference_state
            .try_lock()
            .map_err(|_| PreferenceFileRefusal::PreferenceFileStandstill)?;
        let (preference_data, preference_notes) = self.preference_store_open()?;
        if preference_data != preference_guard.preference_data {
            preference_guard.preference_revision =
                preference_guard.preference_revision.saturating_add(1);
            preference_guard.preference_data = preference_data;
        }
        Ok((preference_guard, preference_notes))
    }

    fn preference_state_commit(
        preference_guard: &mut PreferenceInternalState,
        preference_data: &PreferenceData,
    ) -> PreferenceState {
        preference_guard.preference_revision =
            preference_guard.preference_revision.saturating_add(1);
        preference_guard.preference_data = preference_data.clone();
        PreferenceState {
            preference_revision: preference_guard.preference_revision,
            preference_data: preference_data.clone(),
        }
    }

    fn preference_store_write(
        &self,
        preference_revision: u64,
        preference_data: &PreferenceData,
    ) -> Result<PreferenceState, PreferenceFileRefusal> {
        let mut preference_workspace_guard = self
            .preference_workspace_claim()
            .map_err(preference_claim_convert)?;
        let preference_guard = &mut preference_workspace_guard.preference_guard;
        if preference_revision != preference_guard.preference_revision
            || self.preference_store_open()?.0 != preference_guard.preference_data
        {
            return Err(PreferenceFileRefusal::PreferenceFileConflict);
        }
        let preference_target = preference_folder_resolve(&self.preference_root, preference_data);
        if !preference_path_check(&preference_target)
            || !preference_root_check(
                preference_guard.preference_active_number,
                &preference_target,
            )
        {
            return Err(PreferenceFileRefusal::PreferenceFileActivation);
        }
        let preference_default =
            cadroue_infrastructure::preference::PreferenceEntrance::preference_default_read();
        let preference_content = preference_content_build(preference_data, preference_default)?;
        preference_atomic_write(
            &self.preference_root.join(PREFERENCE_FILE_NAME),
            &preference_content,
        )?;
        Ok(Self::preference_state_commit(
            preference_guard,
            preference_data,
        ))
    }

    fn preference_folder_move(
        &self,
        preference_revision: u64,
        preference_data: &PreferenceData,
    ) -> Result<PreferenceMoveReading, PreferenceFileRefusal> {
        let mut preference_workspace_guard = self
            .preference_workspace_claim()
            .map_err(preference_claim_convert)?;
        if preference_revision
            != preference_workspace_guard
                .preference_guard
                .preference_revision
            || self.preference_store_open()?.0
                != preference_workspace_guard.preference_guard.preference_data
        {
            return Ok(PreferenceMoveReading::PreferenceMoveConflict);
        }
        let preference_default =
            cadroue_infrastructure::preference::PreferenceEntrance::preference_default_read();
        let preference_content = preference_content_build(preference_data, preference_default)?;
        let preference_target = preference_folder_resolve(&self.preference_root, preference_data);
        if !preference_path_check(&preference_target) {
            return Err(PreferenceFileRefusal::PreferenceFileValue);
        }
        let preference_file_path = self.preference_root.join(PREFERENCE_FILE_NAME);
        if preference_root_check(
            preference_workspace_guard
                .preference_guard
                .preference_active_number,
            &preference_target,
        ) {
            preference_atomic_write(&preference_file_path, &preference_content)?;
            return Ok(PreferenceMoveReading::PreferenceMoveAcceptance(
                Self::preference_state_commit(
                    &mut preference_workspace_guard.preference_guard,
                    preference_data,
                ),
            ));
        }
        let preference_old_root = preference_workspace_guard
            .preference_guard
            .preference_active_root
            .clone();
        let Some(preference_transfer) = preference_folder_move(
            &preference_file_path,
            &preference_old_root,
            &preference_target,
            &preference_content,
        )?
        else {
            return Ok(PreferenceMoveReading::PreferenceMoveOccupancy(
                preference_target.to_string_lossy().into_owned(),
            ));
        };
        let preference_guard = &mut preference_workspace_guard.preference_guard;
        preference_guard.preference_active_root = preference_transfer.preference_active_path;
        preference_guard.preference_active_number =
            Some(preference_transfer.preference_active_number);
        let preference_state = Self::preference_state_commit(preference_guard, preference_data);
        preference_folder_remove(&preference_old_root, true);
        preference_workspace_guard._preference_hold_file = preference_transfer.preference_hold_file;
        preference_workspace_guard._preference_folder_list =
            preference_transfer.preference_folder_list;
        preference_hold_remove(&preference_old_root);
        Ok(PreferenceMoveReading::PreferenceMoveAcceptance(
            preference_state,
        ))
    }
}

impl PreferenceWorldPort for PreferenceEntrance {
    fn preference_store_read(
        &self,
    ) -> Result<(PreferenceState, Vec<PreferenceReadNotice>), PreferenceFileRefusal> {
        let (preference_guard, preference_notes) = self.preference_store_load()?;
        Ok((
            PreferenceState {
                preference_revision: preference_guard.preference_revision,
                preference_data: preference_guard.preference_data.clone(),
            },
            preference_notes,
        ))
    }

    fn preference_store_save(
        &self,
        preference_revision: u64,
        preference_data: &PreferenceData,
    ) -> Result<PreferenceState, PreferenceFileRefusal> {
        self.preference_store_write(preference_revision, preference_data)
    }

    fn preference_workspace_move(
        &self,
        preference_revision: u64,
        preference_data: &PreferenceData,
    ) -> Result<PreferenceMoveReading, PreferenceFileRefusal> {
        self.preference_folder_move(preference_revision, preference_data)
    }

    fn preference_workspace_read(
        &self,
    ) -> Result<PreferenceFolderObservation, PreferenceCleanRefusal> {
        let preference_workspace_guard = self.preference_workspace_claim()?;
        Ok(preference_workspace_guard.preference_folder_read())
    }

    fn preference_cleanup_run(
        &self,
        premises_action: PremisesAction,
    ) -> Result<PremisesSummary, PreferenceCleanRefusal> {
        let preference_workspace_guard = self.preference_workspace_claim()?;
        preference_folder_clear(
            preference_workspace_guard.preference_root_read(),
            premises_action,
        )
    }

    fn preference_startup_run(&self) -> Result<PreferenceStartReading, PreferenceFileRefusal> {
        let (preference_guard, preference_start_notes) = self.preference_store_load()?;
        let preference_start_state = PreferenceState {
            preference_revision: preference_guard.preference_revision,
            preference_data: preference_guard.preference_data.clone(),
        };
        let preference_start_activation = self
            .preference_workspace_open(preference_guard, true)
            .map(drop);
        Ok(PreferenceStartReading {
            preference_start_activation,
            preference_start_notes,
            preference_start_state,
        })
    }
}
