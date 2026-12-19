mod audio;
pub mod contract;
mod detector;
mod edit;

use alloc::sync::Arc;

use cadroue_domain::vault::contract::{
    VaultAudioEntry, VaultContract as _, VaultDetectorEntry, VaultEditDraft, VaultEditEntry,
    VaultFailure, VaultStorePort,
};

use crate::vault::contract::{VaultCategory, VaultContract, VaultStorageMode, VaultWorldPort};

pub struct VaultEntrance {
    vault_entrance_world: Arc<dyn VaultWorldPort>,
}

fn vault_mode_convert(
    vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
) -> VaultStorageMode {
    match vault_mode {
        cadroue_domain::vault::contract::VaultStorageMode::VaultFileMode => {
            VaultStorageMode::VaultFileMode
        }
        cadroue_domain::vault::contract::VaultStorageMode::VaultFolderMode(vault_folder) => {
            VaultStorageMode::VaultFolderMode(vault_folder.clone())
        }
    }
}

impl VaultContract for VaultEntrance {
    fn vault_entrance_create(vault_world: Arc<dyn VaultWorldPort>) -> Self {
        VaultEntrance {
            vault_entrance_world: vault_world,
        }
    }
}

impl VaultEntrance {
    fn vault_entry_load<Entry>(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
        vault_reader: fn(&[u8]) -> Result<Entry, VaultFailure>,
        vault_guard: fn(&Entry) -> Result<(), VaultFailure>,
    ) -> Result<Option<Entry>, VaultFailure> {
        cadroue_domain::vault::VaultEntrance::vault_path_check(vault_path)?;
        let vault_content = self
            .vault_entrance_world
            .vault_entry_read(vault_category, vault_path, &vault_mode_convert(vault_mode))
            .map_err(VaultFailure::VaultStorageFailure)?;
        let vault_entry = vault_content.as_deref().map(vault_reader).transpose()?;
        if let Some(vault_item) = &vault_entry {
            vault_guard(vault_item).map_err(|_| VaultFailure::VaultCorruptFailure)?;
        }
        Ok(vault_entry)
    }

    fn vault_entry_save(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
        vault_content: &str,
    ) -> Result<(), VaultFailure> {
        self.vault_entrance_world
            .vault_entry_write(
                vault_category,
                vault_path,
                &vault_mode_convert(vault_mode),
                vault_content,
            )
            .map_err(VaultFailure::VaultStorageFailure)
    }
}

impl VaultStorePort for VaultEntrance {
    fn vault_audio_read(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
    ) -> Result<Option<VaultAudioEntry>, VaultFailure> {
        self.vault_entry_load(
            VaultCategory::VaultCategoryAudio,
            vault_path,
            vault_mode,
            audio::vault_audio_parse,
            cadroue_domain::vault::VaultEntrance::vault_audio_check,
        )
    }

    fn vault_audio_write(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
        vault_entry: &VaultAudioEntry,
    ) -> Result<(), VaultFailure> {
        cadroue_domain::vault::VaultEntrance::vault_path_check(vault_path)?;
        let vault_content = audio::vault_audio_format(vault_entry)?;
        self.vault_entry_save(
            VaultCategory::VaultCategoryAudio,
            vault_path,
            vault_mode,
            &vault_content,
        )
    }

    fn vault_edit_read(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
    ) -> Result<Option<VaultEditEntry>, VaultFailure> {
        self.vault_entry_load(
            VaultCategory::VaultCategoryEdit,
            vault_path,
            vault_mode,
            edit::vault_edit_parse,
            cadroue_domain::vault::VaultEntrance::vault_edit_check,
        )
    }

    fn vault_edit_write(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
        vault_entry: &VaultEditEntry,
    ) -> Result<(), VaultFailure> {
        cadroue_domain::vault::VaultEntrance::vault_path_check(vault_path)?;
        cadroue_domain::vault::VaultEntrance::vault_edit_check(vault_entry)?;
        let vault_content = edit::vault_edit_format(vault_entry)?;
        self.vault_entry_save(
            VaultCategory::VaultCategoryEdit,
            vault_path,
            vault_mode,
            &vault_content,
        )
    }

    fn vault_edit_update(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
        vault_draft: &VaultEditDraft,
    ) -> Result<(), VaultFailure> {
        cadroue_domain::vault::VaultEntrance::vault_path_check(vault_path)?;
        let mut vault_failure: Option<VaultFailure> = None;
        let vault_storage = self.vault_entrance_world.vault_entry_update(
            VaultCategory::VaultCategoryEdit,
            vault_path,
            &vault_mode_convert(vault_mode),
            &mut |vault_existing| {
                let vault_base = match vault_existing {
                    None => None,
                    Some(vault_bytes) => match edit::vault_edit_parse(&vault_bytes) {
                        Ok(vault_entry) => {
                            if cadroue_domain::vault::VaultEntrance::vault_edit_check(&vault_entry)
                                .is_err()
                            {
                                vault_failure = Some(VaultFailure::VaultCorruptFailure);
                                return None;
                            }
                            Some(vault_entry)
                        }
                        Err(vault_error) => {
                            vault_failure = Some(vault_error);
                            return None;
                        }
                    },
                };
                if let Err(vault_error) =
                    cadroue_domain::vault::VaultEntrance::vault_draft_check(vault_draft)
                {
                    vault_failure = Some(vault_error);
                    return None;
                }
                let vault_result =
                    cadroue_domain::vault::VaultEntrance::vault_edit_apply(vault_base, vault_draft);
                match edit::vault_edit_format(&vault_result) {
                    Ok(vault_content) => Some(vault_content),
                    Err(vault_error) => {
                        vault_failure = Some(vault_error);
                        None
                    }
                }
            },
        );
        if let Some(vault_error) = vault_failure {
            return Err(vault_error);
        }
        vault_storage.map_err(VaultFailure::VaultStorageFailure)
    }

    fn vault_detector_read(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
    ) -> Result<Option<VaultDetectorEntry>, VaultFailure> {
        self.vault_entry_load(
            VaultCategory::VaultCategoryDetector,
            vault_path,
            vault_mode,
            detector::vault_detector_parse,
            cadroue_domain::vault::VaultEntrance::vault_detector_check,
        )
    }

    fn vault_detector_write(
        &self,
        vault_path: &str,
        vault_mode: &cadroue_domain::vault::contract::VaultStorageMode,
        vault_entry: &VaultDetectorEntry,
    ) -> Result<(), VaultFailure> {
        cadroue_domain::vault::VaultEntrance::vault_path_check(vault_path)?;
        cadroue_domain::vault::VaultEntrance::vault_detector_check(vault_entry)?;
        let vault_content = detector::vault_detector_format(vault_entry)?;
        self.vault_entry_save(
            VaultCategory::VaultCategoryDetector,
            vault_path,
            vault_mode,
            &vault_content,
        )
    }
}
