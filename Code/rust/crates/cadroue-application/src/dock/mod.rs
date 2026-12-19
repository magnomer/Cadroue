pub mod contract;

use alloc::{string::String, sync::Arc};

use cadroue_domain::nomenclator::NomenclatorEntrance;
use cadroue_domain::nomenclator::contract::{
    NomenclatorContract as _, NomenclatorPolicy, NomenclatorTarget, NomenclatorTargetRefusal,
};
use cadroue_domain::supply::DomainSupply;

use self::contract::{DockContract, DockPlacement, DockRecovery, DockVerification};
use crate::wharf::WharfEntrance;
use crate::wharf::contract::{WharfAllocation, WharfCleanup, WharfDestination};

const DOCK_CANDIDATE_LIMIT: usize = 10_000;
const DOCK_BACKUP_SUFFIX: &str = ".cadbak";

#[derive(Clone)]
pub struct DockEntrance {
    dock_supply: Arc<DomainSupply>,
}

impl DockEntrance {
    pub(crate) fn dock_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            dock_supply: domain_supply,
        }
    }

    fn dock_backup_claim(
        &self,
        dock_allocation: &WharfAllocation,
        dock_suffix: &str,
    ) -> Result<String, String> {
        let dock_path = self.dock_supply.nomenclator_path_port.as_ref();
        let dock_storage = self.dock_supply.depot_storage_port.as_ref();
        let dock_stage_key =
            dock_path.nomenclator_key_read(&dock_allocation.wharf_allocation_target);
        let dock_output_key =
            dock_path.nomenclator_key_read(&dock_allocation.wharf_allocation_output);
        let mut dock_paths = dock_allocation.wharf_allocation_registry.clone();
        dock_paths.extend([dock_stage_key, dock_output_key]);
        for dock_source in &dock_allocation.wharf_allocation_sources {
            let dock_key = dock_path.nomenclator_key_read(&dock_source.wharf_source_path);
            if !dock_key.is_empty() {
                dock_paths.insert(dock_key);
            }
        }
        for _ in 0..DOCK_CANDIDATE_LIMIT {
            let dock_target = NomenclatorTarget {
                nomenclator_target_folder: &dock_allocation.wharf_allocation_folder,
                nomenclator_target_base: &dock_allocation.wharf_allocation_base,
                nomenclator_target_extension: &dock_allocation.wharf_allocation_extension,
                nomenclator_target_policy: NomenclatorPolicy::NomenclatorPolicyOutput,
                nomenclator_target_suffix: dock_suffix,
                nomenclator_target_paths: &dock_paths,
            };
            let dock_resolution =
                NomenclatorEntrance::nomenclator_target_resolve(&dock_target, dock_path)
                    .map_err(dock_refusal_format)?;
            let dock_candidate = dock_resolution.nomenclator_resolution_output;
            if dock_storage.depot_file_claim(&dock_candidate)? {
                return Ok(dock_candidate);
            }
            let Some(dock_key) = dock_resolution
                .nomenclator_resolution_key
                .filter(|dock_entry| !dock_entry.is_empty())
            else {
                return Err(String::from("Could not reserve a free backup path."));
            };
            if !dock_paths.insert(dock_key) {
                return Err(String::from("Could not reserve a free backup path."));
            }
        }
        Err(String::from("Could not reserve a free backup path."))
    }

    fn dock_output_replace(
        &self,
        dock_allocation: &WharfAllocation,
        dock_suffix: &str,
        dock_remove_backup: bool,
    ) -> Result<(), DockPlacement> {
        let dock_storage = self.dock_supply.depot_storage_port.as_ref();
        let dock_stage = &dock_allocation.wharf_allocation_target;
        let dock_output = &dock_allocation.wharf_allocation_output;
        let dock_backup = self
            .dock_backup_claim(dock_allocation, dock_suffix)
            .map_err(|dock_reason| dock_failure_create(dock_reason, Some(dock_stage.clone())))?;
        if let Err(dock_reason) = dock_storage.depot_file_move(dock_output, &dock_backup, true) {
            let _ = dock_storage.depot_file_remove(&dock_backup);
            return Err(dock_failure_create(dock_reason, Some(dock_stage.clone())));
        }
        if let Err(dock_reason) = dock_storage.depot_file_move(dock_stage, dock_output, false) {
            let dock_recovery = self.dock_backup_restore(&dock_backup, dock_output);
            let dock_backup_path = (!matches!(dock_recovery, DockRecovery::DockBackupCompletion))
                .then_some(dock_backup);
            return Err(DockPlacement::DockFailure {
                dock_failure_reason: dock_reason,
                dock_retained_path: Some(dock_stage.clone()),
                dock_backup_path,
                dock_recovery,
            });
        }
        if dock_remove_backup {
            let _ = dock_storage.depot_file_remove(&dock_backup);
        }
        Ok(())
    }

    fn dock_backup_restore(&self, dock_backup: &str, dock_output: &str) -> DockRecovery {
        let dock_storage = self.dock_supply.depot_storage_port.as_ref();
        if dock_storage.depot_file_exist(dock_output) {
            return DockRecovery::DockBackupOccupation;
        }
        match dock_storage.depot_file_move(dock_backup, dock_output, false) {
            Ok(()) => DockRecovery::DockBackupCompletion,
            Err(dock_reason) => DockRecovery::DockBackupFailure(dock_reason),
        }
    }
}

impl DockContract for DockEntrance {
    fn dock_output_publish(
        &self,
        dock_allocation: &WharfAllocation,
        dock_cleanup: &mut WharfCleanup,
    ) -> DockPlacement {
        let dock_stage = &dock_allocation.wharf_allocation_target;
        let dock_output = &dock_allocation.wharf_allocation_output;
        match self.dock_output_read(dock_stage) {
            DockVerification::DockPresence(_) => (),
            DockVerification::DockAbsence(dock_reason) => {
                return dock_failure_create(String::from(dock_reason), None);
            }
            DockVerification::DockFailure(dock_reason) => {
                return dock_failure_create(dock_reason, Some(dock_stage.clone()));
            }
        };
        let dock_result = match dock_allocation.wharf_allocation_destination {
            WharfDestination::WharfReservedOutput => self
                .dock_supply
                .depot_storage_port
                .depot_file_move(dock_stage, dock_output, true)
                .map_err(|dock_reason| dock_failure_create(dock_reason, Some(dock_stage.clone()))),
            WharfDestination::WharfExistingOutput => self.dock_output_replace(
                dock_allocation,
                &dock_allocation.wharf_allocation_suffix,
                false,
            ),
            WharfDestination::WharfReplacementOutput => {
                self.dock_output_replace(dock_allocation, DOCK_BACKUP_SUFFIX, true)
            }
        };
        match dock_result {
            Ok(()) => {
                dock_cleanup.wharf_cleanup_attempt = None;
                if !dock_allocation.wharf_allocation_latch.is_empty()
                    && self
                        .dock_supply
                        .depot_storage_port
                        .depot_file_remove(&dock_allocation.wharf_allocation_latch)
                        .is_err()
                {
                    dock_cleanup
                        .wharf_cleanup_stages
                        .push(dock_allocation.wharf_allocation_latch.clone());
                }
                DockPlacement::DockPublication {
                    dock_output_path: dock_output.clone(),
                    dock_output_name: self
                        .dock_supply
                        .nomenclator_path_port
                        .nomenclator_path_split(dock_output)
                        .map_or_else(
                            || dock_output.clone(),
                            |(_, dock_output_name)| String::from(dock_output_name),
                        ),
                }
            }
            Err(dock_failure) => dock_failure,
        }
    }

    fn dock_output_read(&self, dock_output: &str) -> DockVerification {
        let dock_storage = self.dock_supply.depot_storage_port.as_ref();
        let dock_presence = dock_storage.depot_file_exist(dock_output);
        let dock_bytes = dock_storage
            .depot_file_measure(dock_output)
            .and_then(|dock_value| i64::try_from(dock_value).ok());
        dock_output_check(dock_presence, dock_bytes)
    }
}

fn dock_failure_create(
    dock_failure_reason: String,
    dock_retained_path: Option<String>,
) -> DockPlacement {
    DockPlacement::DockFailure {
        dock_failure_reason,
        dock_retained_path,
        dock_backup_path: None,
        dock_recovery: DockRecovery::DockBackupAbsence,
    }
}

fn dock_output_check(dock_presence: bool, dock_bytes: Option<i64>) -> DockVerification {
    if !dock_presence {
        return DockVerification::DockAbsence("Output file is missing.");
    }
    match dock_bytes {
        Some(dock_value) if dock_value > 0 => DockVerification::DockPresence(dock_value),
        Some(_) => DockVerification::DockAbsence("Output file is empty."),
        None => DockVerification::DockFailure(String::from("Output file size is unavailable.")),
    }
}

fn dock_refusal_format(dock_refusal: NomenclatorTargetRefusal) -> String {
    match dock_refusal {
        NomenclatorTargetRefusal::NomenclatorTargetCeiling => {
            String::from("Could not reserve a free backup path.")
        }
        dock_issue => WharfEntrance::wharf_refusal_format(dock_issue),
    }
}
