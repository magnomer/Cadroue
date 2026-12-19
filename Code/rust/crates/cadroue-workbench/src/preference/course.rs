use alloc::vec::Vec;
use cadroue_application::depot::contract::{
    DepotStoredEntry, DepotStoredRevision, DepotStoredSnapshot, DepotTicket,
};
use cadroue_application::wharf::contract::{WharfMoment, WharfState};

use crate::preference::contract::{
    PreferenceApplyResult, PreferenceCommitReading, PreferenceRefusal, PreferenceSnapshot,
    PreferenceVersion,
};

const PREFERENCE_DAY_TICKS: i64 = 864_000_000_000;
const PREFERENCE_MINUTE_TICKS: i64 = 600_000_000;

#[derive(Clone, Copy)]
pub(super) enum PreferenceApplyKind {
    PreferenceApplyStorage,
    PreferenceApplyActivation,
}

pub(super) fn preference_snapshot_clamp(
    mut preference_snapshot: PreferenceSnapshot,
) -> PreferenceSnapshot {
    preference_snapshot.preference_cleanup_days =
        preference_snapshot.preference_cleanup_days.clamp(1, 365);
    preference_snapshot.preference_volume_default =
        preference_snapshot.preference_volume_default.clamp(0, 100);
    preference_snapshot.preference_frame_pixels =
        preference_snapshot.preference_frame_pixels.clamp(1, 50);
    preference_snapshot.preference_frame_delay =
        preference_snapshot.preference_frame_delay.clamp(0, 5000);
    preference_snapshot.preference_retry_maximum =
        preference_snapshot.preference_retry_maximum.clamp(0, 10);
    preference_snapshot
}

pub(super) fn preference_plan_build(
    preference_current: &PreferenceVersion,
    preference_candidate: &PreferenceSnapshot,
) -> Option<PreferenceApplyKind> {
    if preference_current.preference_snapshot == *preference_candidate {
        return None;
    }
    if preference_current
        .preference_snapshot
        .preference_workspace_folder
        != preference_candidate.preference_workspace_folder
    {
        return Some(PreferenceApplyKind::PreferenceApplyActivation);
    }
    Some(PreferenceApplyKind::PreferenceApplyStorage)
}

pub(super) fn preference_save_resolve(
    preference_result: Result<PreferenceVersion, PreferenceRefusal>,
) -> Result<(Option<PreferenceVersion>, PreferenceApplyResult), PreferenceRefusal> {
    match preference_result {
        Ok(preference_version) => Ok((
            Some(preference_version),
            PreferenceApplyResult::PreferenceApplyCompletion,
        )),
        Err(PreferenceRefusal::PreferenceRefusalConflict) => {
            Ok((None, PreferenceApplyResult::PreferenceApplyConflict))
        }
        Err(preference_refusal) => Err(preference_refusal),
    }
}

pub(super) fn preference_developer_resolve(
    preference_current: bool,
    preference_reading: PreferenceCommitReading,
) -> (bool, PreferenceCommitReading) {
    let preference_flag = match preference_reading.preference_commit_result {
        Some(PreferenceApplyResult::PreferenceApplyCompletion) => !preference_current,
        _ => preference_current,
    };
    (preference_flag, preference_reading)
}

pub(super) fn preference_developer_prepare(
    preference_current: &PreferenceVersion,
    preference_allowance: bool,
) -> Result<PreferenceSnapshot, PreferenceCommitReading> {
    if !preference_allowance {
        return Err(PreferenceCommitReading {
            preference_commit_alteration: false,
            preference_commit_result: Some(PreferenceApplyResult::PreferenceApplyConflict),
        });
    }
    let mut preference_candidate = preference_current.preference_snapshot.clone();
    preference_candidate.preference_developer_mode =
        !preference_candidate.preference_developer_mode;
    Ok(preference_candidate)
}

pub(super) fn preference_direct_prepare(
    preference_current: &PreferenceVersion,
    preference_snapshot: PreferenceSnapshot,
) -> Result<PreferenceSnapshot, PreferenceCommitReading> {
    let mut preference_candidate = preference_current.preference_snapshot.clone();
    preference_candidate.preference_verbosity = preference_snapshot.preference_verbosity;
    if preference_snapshot != preference_candidate {
        return Err(PreferenceCommitReading {
            preference_commit_alteration: false,
            preference_commit_result: Some(PreferenceApplyResult::PreferenceApplyConflict),
        });
    }
    Ok(preference_candidate)
}

fn preference_entry_check(depot_state: WharfState) -> bool {
    !matches!(
        depot_state,
        WharfState::WharfPendingState | WharfState::WharfStateRunning
    )
}

fn preference_ticket_build(
    depot_revision: DepotStoredRevision,
    depot_entry: &DepotStoredEntry,
) -> DepotTicket {
    DepotTicket {
        depot_revision,
        depot_partition: depot_entry.depot_partition,
        depot_work: depot_entry.depot_item.wharf_identity,
        depot_admission: depot_entry.depot_admission,
        depot_generation: depot_entry.depot_generation,
        depot_owner: depot_entry.depot_owner,
    }
}

fn preference_moment_read(preference_moment: WharfMoment) -> i64 {
    preference_moment
        .wharf_moment_ticks
        .saturating_sub(i64::from(preference_moment.wharf_moment_offset) * PREFERENCE_MINUTE_TICKS)
}

pub(super) fn preference_cleanup_select(
    depot_snapshot: &DepotStoredSnapshot,
    preference_moment: WharfMoment,
    preference_days: u32,
) -> Vec<DepotTicket> {
    let preference_moment_utc = preference_moment_read(preference_moment);
    let preference_cutoff = i64::from(preference_days) * PREFERENCE_DAY_TICKS;
    depot_snapshot
        .depot_list
        .iter()
        .filter(|depot_entry| {
            if !preference_entry_check(depot_entry.depot_item.wharf_run_state.wharf_state) {
                return false;
            }
            let preference_entry_moment = depot_entry
                .depot_item
                .wharf_run_state
                .wharf_run_time
                .wharf_finish_time
                .unwrap_or(depot_entry.depot_item.wharf_time);
            preference_moment_utc.saturating_sub(preference_moment_read(preference_entry_moment))
                >= preference_cutoff
        })
        .map(|depot_entry| preference_ticket_build(depot_snapshot.depot_revision, depot_entry))
        .collect()
}

pub(super) fn preference_records_clear(
    depot_snapshot: &DepotStoredSnapshot,
) -> (Vec<DepotTicket>, usize) {
    let mut preference_tickets = Vec::new();
    let mut preference_count = 0usize;
    for depot_entry in &depot_snapshot.depot_list {
        if preference_entry_check(depot_entry.depot_item.wharf_run_state.wharf_state) {
            preference_tickets.push(preference_ticket_build(
                depot_snapshot.depot_revision,
                depot_entry,
            ));
        } else {
            preference_count += 1;
        }
    }
    (preference_tickets, preference_count)
}
