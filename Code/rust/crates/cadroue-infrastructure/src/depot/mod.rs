mod audio;
mod color;
pub mod contract;
mod dossier;
mod item;
mod representation;
mod schema;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::depot::contract::{
    DepotContract as _, DepotFailure, DepotRevision, DepotSnapshot, DepotStoragePort,
};

use crate::depot::contract::{DepotContract, DepotWorldFailure, DepotWorldPort};
use schema::{depot_failure_convert, depot_snapshot_format, depot_snapshot_parse};

pub struct DepotEntrance {
    depot_entrance_world: Arc<dyn DepotWorldPort>,
}

impl DepotContract for DepotEntrance {
    fn depot_entrance_create(depot_world: Arc<dyn DepotWorldPort>) -> Self {
        DepotEntrance {
            depot_entrance_world: depot_world,
        }
    }
}

fn depot_snapshot_validate(depot_bytes: &[u8]) -> Result<DepotSnapshot, DepotFailure> {
    let depot_snapshot = depot_snapshot_parse(depot_bytes)?;
    cadroue_domain::depot::DepotEntrance::depot_snapshot_check(&depot_snapshot)?;
    Ok(depot_snapshot)
}

impl DepotStoragePort for DepotEntrance {
    fn depot_prepare(&self) -> Result<(), DepotFailure> {
        if let Some(depot_bytes) = self
            .depot_entrance_world
            .depot_snapshot_read()
            .map_err(depot_failure_convert)?
        {
            return depot_snapshot_validate(&depot_bytes).map(drop);
        }
        let depot_workspace = self
            .depot_entrance_world
            .depot_number_create()
            .map_err(depot_failure_convert)?;
        let depot_epoch = self
            .depot_entrance_world
            .depot_number_create()
            .map_err(depot_failure_convert)?;
        let depot_snapshot = DepotSnapshot {
            depot_revision: DepotRevision {
                depot_workspace,
                depot_epoch,
                depot_number: None,
            },
            depot_list: Vec::new(),
        };
        let depot_bytes = depot_snapshot_format(&depot_snapshot)?;
        match self
            .depot_entrance_world
            .depot_snapshot_create(&depot_bytes)
        {
            Ok(()) => Ok(()),
            Err(DepotWorldFailure::DepotConflict) => self.depot_snapshot_load().map(drop),
            Err(depot_failure) => Err(depot_failure_convert(depot_failure)),
        }
    }

    fn depot_snapshot_load(&self) -> Result<DepotSnapshot, DepotFailure> {
        let depot_bytes = self
            .depot_entrance_world
            .depot_snapshot_read()
            .map_err(depot_failure_convert)?
            .ok_or(DepotFailure::DepotCorruption)?;
        depot_snapshot_validate(&depot_bytes)
    }

    fn depot_snapshot_replace(
        &self,
        depot_expected_revision: DepotRevision,
        depot_candidate: &DepotSnapshot,
    ) -> Result<(), DepotFailure> {
        let depot_current_bytes = self
            .depot_entrance_world
            .depot_snapshot_read()
            .map_err(depot_failure_convert)?
            .ok_or(DepotFailure::DepotCorruption)?;
        let depot_current = depot_snapshot_validate(&depot_current_bytes)?;
        cadroue_domain::depot::DepotEntrance::depot_replacement_check(
            &depot_current,
            depot_expected_revision,
            depot_candidate,
        )?;
        let depot_candidate_bytes = depot_snapshot_format(depot_candidate)?;
        self.depot_entrance_world
            .depot_snapshot_replace(&depot_current_bytes, &depot_candidate_bytes)
            .map_err(depot_failure_convert)
    }

    fn depot_file_exist(&self, depot_path: &str) -> bool {
        if cadroue_domain::depot::DepotEntrance::depot_path_check(depot_path).is_err() {
            return false;
        }
        self.depot_entrance_world.depot_file_exist(depot_path)
    }

    fn depot_file_measure(&self, depot_path: &str) -> Option<u64> {
        if cadroue_domain::depot::DepotEntrance::depot_path_check(depot_path).is_err() {
            return None;
        }
        self.depot_entrance_world.depot_file_measure(depot_path)
    }

    fn depot_folder_prepare(&self, depot_folder: &str) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_folder)?;
        self.depot_entrance_world.depot_folder_prepare(depot_folder)
    }

    fn depot_folder_claim(&self, depot_folder: &str) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_folder)?;
        self.depot_entrance_world.depot_folder_claim(depot_folder)
    }

    fn depot_file_claim(&self, depot_path: &str) -> Result<bool, String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_path)?;
        self.depot_entrance_world.depot_file_claim(depot_path)
    }

    fn depot_file_write(&self, depot_path: &str, depot_bytes: &[u8]) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_path)?;
        self.depot_entrance_world
            .depot_file_write(depot_path, depot_bytes)
    }

    fn depot_file_copy(&self, depot_source: &str, depot_target: &str) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_source)?;
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_target)?;
        self.depot_entrance_world
            .depot_file_copy(depot_source, depot_target)
    }

    fn depot_file_move(
        &self,
        depot_source: &str,
        depot_target: &str,
        depot_replacement: bool,
    ) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_source)?;
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_target)?;
        self.depot_entrance_world
            .depot_file_move(depot_source, depot_target, depot_replacement)
    }

    fn depot_file_remove(&self, depot_path: &str) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_path)?;
        self.depot_entrance_world.depot_file_remove(depot_path)
    }

    fn depot_folder_clear(&self, depot_folder: &str) -> Result<(), String> {
        cadroue_domain::depot::DepotEntrance::depot_path_check(depot_folder)?;
        self.depot_entrance_world.depot_folder_clear(depot_folder)
    }
}
