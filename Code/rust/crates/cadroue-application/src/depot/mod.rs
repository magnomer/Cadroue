mod admission;
pub mod contract;
mod conversion;
mod transition;

use self::{contract::*, conversion::*};
use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken};
use crate::wayfinder::{WayfinderEntrance, contract::WayfinderContract as _};
use crate::wharf::WharfEntrance;
use crate::wharf::contract::{WharfContract as _, WharfItem, WharfMoment};
use alloc::{collections::BTreeSet, string::String, sync::Arc, vec::Vec};
use cadroue_domain::depot::{
    DepotEntrance as DepotDomain,
    contract::{self as domain, DepotContract as _},
};
use cadroue_domain::supply::DomainSupply;
use cadroue_domain::{
    timekeeper::{TimekeeperEntrance, contract::TimekeeperContract as _},
    waybill::contract::WaybillMoment,
};
use core::sync::atomic::AtomicBool;

#[derive(Clone)]
pub struct DepotEntrance {
    depot_entrance_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
    wayfinder_entrance: WayfinderEntrance,
}

fn depot_owner_read(
    depot_owner: domain::DepotFact<domain::DepotOwner>,
) -> DepotStoredFact<DepotStoredOwner> {
    depot_fact_read(depot_owner, |depot_owner| DepotStoredOwner {
        depot_runner: depot_owner.depot_runner,
        depot_process: depot_owner.depot_process,
        depot_creation: depot_owner.depot_creation,
        depot_renewal: WharfEntrance::wharf_moment_read(depot_owner.depot_renewal),
    })
}

impl DepotEntrance {
    fn depot_candidate_commit(
        &self,
        depot_expected_revision: domain::DepotRevision,
        depot_candidate: &domain::DepotSnapshot,
    ) -> Result<(), DepotFailure> {
        self.depot_entrance_supply
            .depot_storage_port
            .depot_snapshot_replace(depot_expected_revision, depot_candidate)
            .map_err(depot_failure_read)
    }
    fn depot_time_read(&self) -> Result<WaybillMoment, DepotFailure> {
        self.depot_entrance_supply
            .timekeeper_port
            .timekeeper_moment_read()
            .and_then(TimekeeperEntrance::timekeeper_moment_convert)
            .ok_or(DepotFailure::DepotUnavailability)
    }
    fn depot_snapshot_load(&self) -> Result<domain::DepotSnapshot, DepotFailure> {
        self.depot_entrance_supply
            .depot_storage_port
            .depot_snapshot_load()
            .map_err(depot_failure_read)
    }
    pub(crate) fn depot_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        DepotEntrance {
            marshal_entrance: MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply)),
            wayfinder_entrance: WayfinderEntrance::wayfinder_entrance_create(Arc::clone(
                &domain_supply,
            )),
            depot_entrance_supply: domain_supply,
        }
    }
    fn depot_seals_load(&self, depot_snapshot: &DepotStoredSnapshot) -> DepotSealTable {
        let (depot_batches, depot_list) = admission::depot_sources_read(depot_snapshot);
        let depot_keys = depot_list
            .into_iter()
            .map(|(depot_tab, depot_path)| {
                (
                    depot_tab,
                    self.wayfinder_entrance.wayfinder_key_read(depot_path),
                )
            })
            .collect();
        admission::depot_seals_build(depot_batches, depot_keys)
    }
    fn depot_cohort_commit(
        &self,
        depot_expected_revision: DepotStoredRevision,
        depot_partition: [u8; 16],
        depot_list: Vec<(WharfItem, DepotMetadata)>,
    ) -> Result<DepotStoredRevision, DepotFailure> {
        if depot_list.is_empty() || depot_partition == [0; 16] {
            return Err(DepotFailure::DepotRefusal);
        }
        let depot_expected_revision = depot_revision_convert(depot_expected_revision);
        let depot_current = self.depot_snapshot_load()?;
        if depot_expected_revision != depot_current.depot_revision {
            return Err(DepotFailure::DepotConflict);
        }
        let depot_revision = DepotDomain::depot_revision_create(depot_expected_revision)
            .map_err(depot_failure_read)?;
        let depot_admission = depot_revision
            .depot_number
            .ok_or(DepotFailure::DepotExhaustion)?;
        let mut depot_candidate = depot_current;
        depot_candidate.depot_revision = depot_revision;
        let depot_sentinel = &self.depot_entrance_supply.sentinel_probe_port;
        let (depot_instance, depot_pid) = (
            depot_sentinel.sentinel_instance_read(),
            depot_sentinel.sentinel_current_read(),
        );
        for (depot_item, mut depot_metadata) in depot_list {
            depot_relay_apply(&mut depot_metadata, depot_instance, depot_pid);
            let depot_item = WharfEntrance::wharf_item_convert(depot_item);
            depot_candidate.depot_list.push(depot_entry_build(
                depot_metadata,
                depot_item,
                depot_partition,
                depot_admission,
            ));
        }
        self.depot_candidate_commit(depot_expected_revision, &depot_candidate)?;
        Ok(depot_revision_read(depot_revision))
    }
}

macro_rules! depot_storage_run {
    ($(fn $depot_method:ident($($depot_arg:ident: $depot_type:ty),*) -> $depot_output:ty;)+) => {$(
        fn $depot_method(&self, $($depot_arg: $depot_type),*) -> $depot_output {
            self.depot_entrance_supply.depot_storage_port.$depot_method($($depot_arg),*)
        }
    )+};
    (@marshal $(fn $depot_method:ident($($depot_arg:ident: $depot_type:ty),*)
        -> $depot_output:ty => $depot_target:ident;)+) => {$(
        fn $depot_method(&self, $($depot_arg: $depot_type),*) -> $depot_output {
            self.marshal_entrance.$depot_target($($depot_arg),*)
        }
    )+};
}

impl DepotContract for DepotEntrance {
    fn depot_work_run(
        &self,
        depot_order: DepotWorkOrder,
        depot_cancellation: &AtomicBool,
    ) -> DepotWorkResult {
        depot_work_run(self, depot_order, depot_cancellation)
    }

    depot_storage_run! {
        @marshal
        fn depot_work_cancel(depot_token: MarshalToken) -> MarshalStatus => marshal_task_cancel;
        fn depot_drain_run(depot_token_list: &[MarshalToken], depot_timeout: u64)
            -> Vec<MarshalStatus> => marshal_drain_run;
    }

    fn depot_prepare(&self) -> Result<(), DepotFailure> {
        self.depot_entrance_supply
            .depot_storage_port
            .depot_prepare()
            .map_err(depot_failure_read)
    }
    fn depot_moment_read(&self) -> Result<WharfMoment, DepotFailure> {
        self.depot_time_read().map(WharfEntrance::wharf_moment_read)
    }

    fn depot_transition_apply(
        &self,
        depot_ticket: DepotTicket,
        depot_transition: DepotTransition,
    ) -> Result<DepotReceipt, DepotFailure> {
        let depot_current = self.depot_snapshot_load()?;
        let depot_position = transition::depot_entry_find(&depot_current, &depot_ticket)?;
        let depot_entry = depot_current
            .depot_list
            .get(depot_position)
            .ok_or(DepotFailure::DepotConflict)?;
        let depot_owner = depot_owner_read(depot_entry.depot_owner);
        transition::depot_ticket_check(depot_entry, &depot_ticket, depot_owner, &depot_transition)?;
        let depot_sentinel = &self.depot_entrance_supply.sentinel_probe_port;
        let depot_claim_flag = matches!(depot_transition, DepotTransition::DepotClaimAction { .. });
        let depot_instance = (depot_claim_flag
            || matches!(depot_owner, DepotStoredFact::DepotValue(_)))
        .then(|| {
            depot_sentinel
                .sentinel_instance_read()
                .ok_or(DepotFailure::DepotUnavailability)
        })
        .transpose()?;
        let depot_evidence =
            transition::depot_probe_select(&depot_transition, depot_owner, depot_instance)
                .map(|depot_target| depot_sentinel.sentinel_instance_check(depot_target));
        transition::depot_owner_check(
            depot_owner,
            depot_instance,
            &depot_transition,
            depot_evidence,
        )?;
        let depot_revision = DepotDomain::depot_revision_create(depot_current.depot_revision)
            .map_err(depot_failure_read)?;

        let mut depot_receipt = depot_receipt_create(depot_ticket, depot_revision);
        {
            let mut depot_paths =
                transition::depot_paths_read(&depot_current, depot_ticket.depot_work)
                    .map(|depot_path| self.wayfinder_entrance.wayfinder_key_read(depot_path));
            match &depot_transition {
                DepotTransition::DepotClaimAction { .. } => {
                    depot_receipt.depot_exclusions = depot_paths.collect()
                }
                DepotTransition::DepotRenewalAction(depot_output) => {
                    let depot_key = self.wayfinder_entrance.wayfinder_key_read(depot_output);
                    if depot_paths.any(|depot_path| depot_path == depot_key) {
                        return Err(DepotFailure::DepotRefusal);
                    }
                }
                _ => {}
            }
        }
        let depot_expected_revision = depot_current.depot_revision;
        let mut depot_candidate = depot_current;
        depot_candidate.depot_revision = depot_revision;
        if matches!(depot_transition, DepotTransition::DepotRemovalAction) {
            depot_candidate.depot_list.retain(|depot_entry| {
                depot_entry.depot_item.waybill_identity != depot_ticket.depot_work
            });
        } else {
            let depot_moment = self.depot_time_read()?;
            let depot_entry = depot_candidate
                .depot_list
                .get_mut(depot_position)
                .ok_or(DepotFailure::DepotConflict)?;
            let mut depot_item = WharfEntrance::wharf_item_read(depot_entry.depot_item.clone());
            if let DepotTransition::DepotRenewalAction(depot_output) = &depot_transition {
                let depot_leaf = self.wayfinder_entrance.wayfinder_leaf_read(depot_output);
                depot_item.wharf_output_name = depot_leaf.into();
            }
            transition::depot_entry_update(
                depot_entry,
                &mut depot_item,
                depot_transition,
                depot_revision,
                depot_instance,
                depot_moment,
                WharfEntrance::wharf_moment_read(depot_moment),
            )?;
            depot_entry.depot_item = WharfEntrance::wharf_item_convert(depot_item);
            depot_receipt.depot_ticket.depot_generation = depot_entry.depot_generation;
            depot_receipt.depot_ticket.depot_owner = depot_owner_read(depot_entry.depot_owner);
        }
        self.depot_candidate_commit(depot_expected_revision, &depot_candidate)?;
        Ok(depot_receipt)
    }

    fn depot_seals_read(&self) -> Result<DepotSealTable, DepotFailure> {
        self.depot_snapshot_read()
            .map(|depot_snapshot| self.depot_seals_load(&depot_snapshot))
    }

    fn depot_snapshot_read(&self) -> Result<DepotStoredSnapshot, DepotFailure> {
        let depot_snapshot = self.depot_snapshot_load()?;
        let depot_list = depot_snapshot
            .depot_list
            .into_iter()
            .map(|depot_entry| DepotStoredEntry {
                depot_owner: depot_owner_read(depot_entry.depot_owner),
                depot_metadata: depot_metadata_read(&depot_entry),
                depot_item: WharfEntrance::wharf_item_read(depot_entry.depot_item),
                depot_partition: depot_entry.depot_partition,
                depot_admission: depot_entry.depot_admission,
                depot_generation: depot_entry.depot_generation,
            })
            .collect();
        Ok(DepotStoredSnapshot {
            depot_revision: depot_revision_read(depot_snapshot.depot_revision),
            depot_list,
        })
    }

    depot_storage_run! {
        fn depot_file_exist(depot_path: &str) -> bool;
        fn depot_file_measure(depot_path: &str) -> Option<u64>;
        fn depot_folder_prepare(depot_folder: &str) -> Result<(), String>;
        fn depot_file_claim(depot_path: &str) -> Result<bool, String>;
        fn depot_file_write(depot_path: &str, depot_bytes: &[u8]) -> Result<(), String>;
        fn depot_file_copy(depot_source: &str, depot_target: &str) -> Result<(), String>;
        fn depot_file_move(
            depot_source: &str, depot_target: &str, depot_replacement: bool
        ) -> Result<(), String>;
        fn depot_file_remove(depot_path: &str) -> Result<(), String>;
        fn depot_folder_clear(depot_folder: &str) -> Result<(), String>;
    }
}

fn depot_work_run(
    depot_entrance: &DepotEntrance,
    depot_order: DepotWorkOrder,
    depot_cancellation: &AtomicBool,
) -> DepotWorkResult {
    let (depot_snapshot, depot_moment) = match depot_entrance
        .depot_snapshot_read()
        .and_then(|depot_snapshot| Ok((depot_snapshot, depot_entrance.depot_time_read()?)))
    {
        Ok(depot_context) => depot_context,
        Err(depot_failure) => {
            return DepotWorkResult {
                depot_result_rows: Vec::new(),
                depot_result_ending: DepotWorkEnding::DepotEndingFailure(depot_failure),
            };
        }
    };
    let mut depot_ending = DepotWorkEnding::DepotEndingCompletion;
    let depot_seals = depot_entrance.depot_seals_load(&depot_snapshot);
    let wayfinder_entrance = &depot_entrance.wayfinder_entrance;
    let (depot_output, depot_paths) =
        admission::depot_exclusions_read(&depot_snapshot, &depot_order.depot_order_entries);
    let mut depot_registry: BTreeSet<String> = depot_output
        .into_iter()
        .map(|depot_path| wayfinder_entrance.wayfinder_key_read(depot_path))
        .collect();
    let mut depot_states = Vec::with_capacity(depot_order.depot_order_entries.len());
    for depot_entry in &depot_order.depot_order_entries {
        if admission::depot_cancel_check(depot_cancellation, &mut depot_ending) {
            break;
        }
        let depot_key = wayfinder_entrance.wayfinder_key_read(&depot_entry.depot_entry_path);
        let depot_presence = depot_entrance.depot_file_exist(&depot_entry.depot_entry_path);
        depot_states.push(admission::depot_state_select(
            &depot_seals,
            &depot_order,
            depot_entry,
            &depot_key,
            &depot_registry,
            depot_presence,
        ));
    }
    depot_registry.extend(
        depot_paths
            .into_iter()
            .map(|depot_path| wayfinder_entrance.wayfinder_key_read(depot_path)),
    );
    let (depot_origin, depot_entirety) = (
        depot_order.depot_order_origin,
        depot_order.depot_order_entirety,
    );
    let (mut depot_rows, depot_drafts) = admission::depot_rows_build(depot_order, depot_states);
    let depot_supply = &depot_entrance.depot_entrance_supply;
    let depot_mintage = &depot_supply.mintage_port;
    let wharf_entrance = WharfEntrance::wharf_entrance_create(Arc::clone(depot_supply));
    let mut depot_sequence = Default::default();
    let mut depot_proposals = Vec::with_capacity(depot_drafts.len());
    for (mut wharf_order, depot_metadata, _, depot_members) in depot_drafts {
        if admission::depot_cancel_check(depot_cancellation, &mut depot_ending) {
            break;
        }
        let depot_result = depot_mintage.mintage_id_create().and_then(|depot_work| {
            wharf_order.wharf_item_work = depot_work;
            wharf_order.wharf_item_moment = WharfEntrance::wharf_moment_read(depot_moment);
            wharf_entrance.wharf_item_create(&wharf_order, &depot_registry, &mut depot_sequence)
        });
        let depot_state = (
            &mut depot_registry,
            &mut depot_proposals,
            &mut depot_rows,
            &mut depot_ending,
        );
        admission::depot_proposal_record(
            depot_result,
            (depot_metadata, depot_entirety, &depot_members),
            depot_state,
        );
    }
    if !admission::depot_cancel_check(depot_cancellation, &mut depot_ending)
        && !depot_proposals.is_empty()
    {
        let depot_part = if depot_origin != [0; 16] {
            Ok(depot_origin)
        } else {
            depot_mintage
                .mintage_id_create()
                .map_err(|_| DepotFailure::DepotUnavailability)
        };
        if let Err(depot_failure) = depot_part.and_then(|depot_part| {
            depot_entrance.depot_cohort_commit(
                depot_snapshot.depot_revision,
                depot_part,
                depot_proposals,
            )
        }) {
            depot_ending = DepotWorkEnding::DepotEndingFailure(depot_failure);
        }
    }
    DepotWorkResult {
        depot_result_rows: depot_rows,
        depot_result_ending: depot_ending,
    }
}
