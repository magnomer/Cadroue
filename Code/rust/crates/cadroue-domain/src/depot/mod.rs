pub mod contract;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
};
use core::num::NonZeroU64;

use crate::depot::contract::{
    DepotContract, DepotEntry, DepotFact, DepotFact::DepotValue, DepotFailure, DepotMeasurement,
    DepotRevision, DepotSnapshot, DepotTarget,
};
use crate::waybill::{
    WaybillEntrance,
    contract::{WaybillContract, WaybillMoment, WaybillState},
};

pub struct DepotEntrance;

impl DepotContract for DepotEntrance {
    fn depot_revision_create(depot_revision: DepotRevision) -> Result<DepotRevision, DepotFailure> {
        depot_revision_check(depot_revision)?;
        let depot_number = depot_revision
            .depot_number
            .map_or(0, NonZeroU64::get)
            .checked_add(1)
            .ok_or(DepotFailure::DepotExhaustion)?;
        Ok(DepotRevision {
            depot_number: NonZeroU64::new(depot_number),
            ..depot_revision
        })
    }

    fn depot_snapshot_check(depot_snapshot: &DepotSnapshot) -> Result<(), DepotFailure> {
        depot_revision_check(depot_snapshot.depot_revision)?;
        let depot_number = depot_snapshot
            .depot_revision
            .depot_number
            .map_or(0, NonZeroU64::get);
        let mut depot_index = BTreeSet::new();
        for depot_entry in &depot_snapshot.depot_list {
            if !depot_index.insert(depot_entry.depot_item.waybill_identity)
                || !depot_entry_check(depot_entry, depot_number)
            {
                return Err(DepotFailure::DepotCorruption);
            }
        }
        Ok(())
    }

    fn depot_replacement_check(
        depot_current: &DepotSnapshot,
        depot_expected_revision: DepotRevision,
        depot_candidate: &DepotSnapshot,
    ) -> Result<(), DepotFailure> {
        if depot_current.depot_revision != depot_expected_revision {
            return Err(DepotFailure::DepotConflict);
        }
        let depot_revision = Self::depot_revision_create(depot_expected_revision)?;
        if depot_candidate.depot_revision != depot_revision {
            return Err(DepotFailure::DepotConflict);
        }
        Self::depot_snapshot_check(depot_candidate).map_err(|_| DepotFailure::DepotRefusal)?;
        let mut depot_map: BTreeMap<_, _> = depot_current
            .depot_list
            .iter()
            .map(|depot_entry| (depot_entry.depot_item.waybill_identity, depot_entry))
            .collect();
        for depot_entry in &depot_candidate.depot_list {
            match depot_map.remove(&depot_entry.depot_item.waybill_identity) {
                Some(depot_old_entry) => {
                    depot_change_check(depot_old_entry, depot_entry, depot_revision)?
                }
                None if Some(depot_entry.depot_admission) != depot_revision.depot_number
                    || depot_entry.depot_generation != 0
                    || depot_entry.depot_owner != DepotFact::DepotAbsence
                    || depot_entry.depot_item.waybill_run_state.waybill_state
                        != WaybillState::WaybillPendingState =>
                {
                    return Err(DepotFailure::DepotRefusal);
                }
                None => (),
            }
        }
        if depot_map
            .values()
            .any(|depot_entry| depot_entry.depot_owner != DepotFact::DepotAbsence)
        {
            return Err(DepotFailure::DepotRefusal);
        }
        Ok(())
    }

    fn depot_path_check(depot_path: &str) -> Result<(), String> {
        if depot_path.trim().is_empty() {
            return Err(String::from("depot path is empty"));
        }
        if depot_path.contains('\0') {
            return Err(String::from("depot path contains a null byte"));
        }
        Ok(())
    }
}

fn depot_revision_check(depot_revision: DepotRevision) -> Result<(), DepotFailure> {
    if depot_revision.depot_workspace == [0; 16] || depot_revision.depot_epoch == [0; 16] {
        return Err(DepotFailure::DepotCorruption);
    }
    Ok(())
}

fn depot_change_check(
    depot_old_entry: &DepotEntry,
    depot_entry: &DepotEntry,
    depot_revision: DepotRevision,
) -> Result<(), DepotFailure> {
    if depot_old_entry.depot_admission != depot_entry.depot_admission
        || depot_old_entry.depot_partition != depot_entry.depot_partition
        || depot_old_entry.depot_item.waybill_batch != depot_entry.depot_item.waybill_batch
        || depot_old_entry.depot_item.waybill_time != depot_entry.depot_item.waybill_time
        || depot_old_entry.depot_item.waybill_kind != depot_entry.depot_item.waybill_kind
        || depot_old_entry.depot_item.waybill_source != depot_entry.depot_item.waybill_source
        || depot_old_entry.depot_item.waybill_merge_sources
            != depot_entry.depot_item.waybill_merge_sources
    {
        return Err(DepotFailure::DepotConflict);
    }
    if let (DepotValue(depot_count), DepotValue(depot_number)) =
        (depot_old_entry.depot_attempt, depot_entry.depot_attempt)
    {
        if depot_number < depot_count {
            return Err(DepotFailure::DepotConflict);
        }
    } else if matches!(depot_old_entry.depot_attempt, DepotValue(_)) {
        return Err(DepotFailure::DepotConflict);
    }
    depot_timeline_check(depot_old_entry, depot_entry)?;
    if let DepotValue(depot_owner) = depot_entry.depot_owner {
        if NonZeroU64::new(depot_entry.depot_generation) == depot_revision.depot_number {
            if depot_old_entry.depot_owner != DepotFact::DepotAbsence {
                return Err(DepotFailure::DepotConflict);
            }
            return Ok(());
        }
        let DepotValue(depot_last_owner) = depot_old_entry.depot_owner else {
            return Err(DepotFailure::DepotConflict);
        };
        if depot_last_owner.depot_runner != depot_owner.depot_runner
            || depot_last_owner.depot_process != depot_owner.depot_process
            || depot_last_owner.depot_creation != depot_owner.depot_creation
            || WaybillEntrance::waybill_instant_read(depot_owner.depot_renewal)
                < WaybillEntrance::waybill_instant_read(depot_last_owner.depot_renewal)
        {
            return Err(DepotFailure::DepotConflict);
        }
    }
    if depot_entry.depot_generation != depot_old_entry.depot_generation {
        return Err(DepotFailure::DepotConflict);
    }
    Ok(())
}

fn depot_timeline_check(
    depot_old_entry: &DepotEntry,
    depot_entry: &DepotEntry,
) -> Result<(), DepotFailure> {
    let depot_old_time = &depot_old_entry
        .depot_item
        .waybill_run_state
        .waybill_run_time;
    let depot_new_time = &depot_entry.depot_item.waybill_run_state.waybill_run_time;
    let depot_old_renewal = match depot_old_entry.depot_owner {
        DepotValue(depot_owner) => Some(depot_owner.depot_renewal),
        _ => None,
    };
    let depot_last_time = [
        Some(depot_old_entry.depot_item.waybill_time),
        depot_old_time.waybill_start_time,
        depot_old_time.waybill_finish_time,
        depot_old_renewal,
    ]
    .into_iter()
    .flatten()
    .map(WaybillEntrance::waybill_instant_read)
    .max()
    .unwrap_or(0);
    let depot_new_renewal = match depot_entry.depot_owner {
        DepotValue(depot_owner) if depot_old_renewal != Some(depot_owner.depot_renewal) => {
            Some(depot_owner.depot_renewal)
        }
        _ => None,
    };
    for depot_moment in [
        depot_new_time
            .waybill_start_time
            .filter(|&depot_value| depot_old_time.waybill_start_time != Some(depot_value)),
        depot_new_time
            .waybill_finish_time
            .filter(|&depot_value| depot_old_time.waybill_finish_time != Some(depot_value)),
        depot_new_renewal,
    ]
    .into_iter()
    .flatten()
    {
        if WaybillEntrance::waybill_instant_read(depot_moment) < depot_last_time {
            return Err(DepotFailure::DepotRefusal);
        }
    }
    Ok(())
}

fn depot_moment_check(depot_time: WaybillMoment) -> bool {
    (-840..=840).contains(&depot_time.waybill_moment_offset)
        && (0..=3_155_378_975_999_999_999).contains(&depot_time.waybill_moment_ticks)
        && (0..=3_155_378_975_999_999_999)
            .contains(&WaybillEntrance::waybill_instant_read(depot_time))
}

fn depot_number_check(depot_fact: DepotFact<f64>) -> bool {
    match depot_fact {
        DepotValue(depot_value) => depot_value.is_finite() && depot_value >= 0.0,
        _ => true,
    }
}

fn depot_measurement_check(depot_fact: DepotFact<DepotMeasurement>) -> bool {
    let DepotValue(depot_measurement) = depot_fact else {
        return true;
    };
    depot_number_check(depot_measurement.depot_keyframe)
        && match depot_measurement.depot_loudness {
            DepotValue(depot_value) => depot_value.is_finite(),
            _ => true,
        }
}

fn depot_entry_check(depot_entry: &DepotEntry, depot_number: u64) -> bool {
    if let DepotValue(depot_relay) = depot_entry.depot_relay
        && (depot_relay.depot_identity == [0; 16]
            || depot_relay.depot_target == DepotTarget::DepotTargetTab([0; 16])
            || matches!(depot_relay.depot_process, DepotValue(depot_process) if depot_process <= 0))
    {
        return false;
    }
    let depot_state = &depot_entry.depot_item.waybill_run_state;
    if let DepotValue(depot_owner) = depot_entry.depot_owner
        && (depot_owner.depot_runner == [0; 16]
            || depot_owner.depot_process <= 0
            || depot_owner.depot_creation == 0
            || !depot_moment_check(depot_owner.depot_renewal)
            || depot_entry.depot_generation == 0)
    {
        return false;
    }
    depot_entry.depot_item.waybill_identity != [0; 16]
        && depot_entry.depot_partition != [0; 16]
        && depot_entry.depot_admission.get() <= depot_number
        && depot_entry.depot_generation <= depot_number
        && (depot_entry.depot_generation == 0
            || depot_entry.depot_generation > depot_entry.depot_admission.get())
        && (depot_state.waybill_state == WaybillState::WaybillStateRunning)
            == matches!(depot_entry.depot_owner, DepotValue(_))
        && (!matches!(depot_entry.depot_owner, DepotValue(_))
            || depot_state.waybill_run_time.waybill_finish_time.is_none())
        && depot_entry.depot_tab != DepotValue([0; 16])
        && depot_entry.depot_stage != DepotValue([0; 16])
        && depot_number_check(depot_entry.depot_merge_seconds)
        && depot_measurement_check(depot_entry.depot_source_fact)
        && depot_measurement_check(depot_entry.depot_output_fact)
}
