pub mod contract;
mod conversion;
mod edit;

use alloc::sync::Arc;

use cadroue_domain::supply::DomainSupply;
use cadroue_domain::vault::contract as vault;

use self::contract::{
    VaultAudioEntry, VaultContract, VaultDetectorEntry, VaultEditDraft, VaultEditEntry,
    VaultFailure,
};

#[derive(Clone)]
pub struct VaultEntrance {
    vault_entrance_supply: Arc<DomainSupply>,
}

impl VaultEntrance {
    pub(crate) fn vault_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        VaultEntrance {
            vault_entrance_supply: domain_supply,
        }
    }

    fn vault_mode_read(&self) -> Result<vault::VaultStorageMode, VaultFailure> {
        let (vault_version, _) = self
            .vault_entrance_supply
            .preference_store_port
            .preference_store_read()
            .map_err(|vault_refusal| {
                VaultFailure::VaultStorageFailure(alloc::format!("{vault_refusal:?}"))
            })?;
        if vault_version
            .preference_snapshot
            .preference_workspace_storage
        {
            Ok(vault::VaultStorageMode::VaultFolderMode(
                vault_version
                    .preference_snapshot
                    .preference_workspace_folder,
            ))
        } else {
            Ok(vault::VaultStorageMode::VaultFileMode)
        }
    }
}

macro_rules! vault_store_run {
    (@read $vault_method:ident, $vault_type:ty, $vault_build:path) => {
        fn $vault_method(&self, vault_path: &str) -> Result<Option<$vault_type>, VaultFailure> {
            let vault_mode = self.vault_mode_read()?;
            self.vault_entrance_supply
                .vault_store_port
                .$vault_method(vault_path, &vault_mode)
                .map(|vault_entry| vault_entry.map($vault_build))
                .map_err(conversion::vault_failure_convert)
        }
    };
    (@write $vault_method:ident, $vault_type:ty, $vault_convert:path) => {
        fn $vault_method(
            &self,
            vault_path: &str,
            vault_input: &$vault_type,
        ) -> Result<(), VaultFailure> {
            let vault_mode = self.vault_mode_read()?;
            self.vault_entrance_supply
                .vault_store_port
                .$vault_method(vault_path, &vault_mode, &$vault_convert(vault_input))
                .map_err(conversion::vault_failure_convert)
        }
    };
}

impl VaultContract for VaultEntrance {
    vault_store_run!(@read vault_audio_read, VaultAudioEntry, conversion::vault_entry_build);
    vault_store_run!(@write vault_audio_write, VaultAudioEntry, conversion::vault_entry_convert);
    vault_store_run!(@read vault_edit_read, VaultEditEntry, edit::vault_edit_build);
    vault_store_run!(@write vault_edit_write, VaultEditEntry, edit::vault_edit_convert);
    vault_store_run!(@write vault_edit_update, VaultEditDraft, edit::vault_draft_convert);
    vault_store_run!(
        @read vault_detector_read,
        VaultDetectorEntry,
        conversion::vault_detector_build
    );
    vault_store_run!(
        @write vault_detector_write,
        VaultDetectorEntry,
        conversion::vault_detector_convert
    );
}
