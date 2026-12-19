use alloc::vec::Vec;

use cadroue_application::depot::contract::{
    DepotFailure, DepotStoredEntry, DepotStoredFact, DepotStoredRevision, DepotStoredSnapshot,
    DepotTicket, DepotTransition,
};
use cadroue_application::sentinel::contract::SentinelIdentity;
use cadroue_application::wharf::contract::{WharfStage, WharfState};

use crate::foreman::contract::{
    ForemanBoard, ForemanFailure, ForemanItemRemoval, ForemanRefusal, ForemanSnapshot,
    ForemanStage, ForemanStation, ForemanStatus, ForemanSummary, ForemanWorkRow,
};

use super::ForemanSession;
use super::course::ForemanBoardOrder;
use super::session::{ForemanStationEntry, foreman_position_find, foreman_snapshot_find};

pub(super) fn foreman_board_build(foreman_session: &ForemanSession) -> ForemanBoard {
    let foreman_board_stations = foreman_session
        .foreman_stations
        .iter()
        .map(|foreman_entry| ForemanStation {
            foreman_station_id: foreman_entry.foreman_entry_id,
            foreman_station_tab: foreman_entry.foreman_entry_tab,
            foreman_station_runner: foreman_entry.foreman_entry_runner,
            foreman_station_respite: foreman_entry.foreman_entry_respite,
            foreman_station_running: foreman_entry.foreman_entry_running,
            foreman_station_suspension: false,
        })
        .collect();
    ForemanBoard {
        foreman_board_stations,
    }
}

pub(super) fn foreman_snapshots_build(foreman_session: &ForemanSession) -> Vec<ForemanSnapshot> {
    foreman_session
        .foreman_stations
        .iter()
        .flat_map(|foreman_entry| foreman_jobs_build(foreman_session, foreman_entry))
        .collect()
}

pub(super) fn foreman_status_build(
    foreman_session: &ForemanSession,
    foreman_station: [u8; 16],
) -> Option<ForemanStatus> {
    let foreman_index = foreman_position_find(foreman_session, foreman_station)?;
    let foreman_entry = foreman_session.foreman_stations.get(foreman_index)?;
    let foreman_jobs = foreman_jobs_build(foreman_session, foreman_entry);
    Some(ForemanStatus {
        foreman_status_station: foreman_entry.foreman_entry_id,
        foreman_status_tab: foreman_entry.foreman_entry_tab,
        foreman_status_index: foreman_index,
        foreman_status_stations: foreman_session.foreman_stations.len(),
        foreman_status_availability: foreman_session.foreman_summary.foreman_summary_availability,
        foreman_status_total: foreman_session.foreman_summary.foreman_summary_total,
        foreman_status_completion: foreman_session.foreman_summary.foreman_summary_completion,
        foreman_status_success: foreman_session.foreman_summary.foreman_summary_success,
        foreman_status_remainder: foreman_session.foreman_summary.foreman_summary_remainder,
        foreman_status_backlog: foreman_session.foreman_summary.foreman_summary_backlog,
        foreman_status_running: foreman_entry.foreman_entry_running,
        foreman_status_respite: foreman_entry.foreman_entry_respite,
        foreman_status_suspension: false,
        foreman_status_automation: foreman_entry.foreman_entry_auto,
        foreman_status_jobs: foreman_jobs,
        foreman_status_fault: foreman_entry.foreman_entry_fault.clone(),
        foreman_status_caution: foreman_entry.foreman_entry_caution,
    })
}

fn foreman_jobs_build(
    foreman_session: &ForemanSession,
    foreman_entry: &ForemanStationEntry,
) -> Vec<ForemanSnapshot> {
    let mut foreman_jobs = Vec::new();
    for foreman_row in &foreman_session.foreman_summary.foreman_summary_running {
        if foreman_row.foreman_row_runner != foreman_entry.foreman_entry_runner {
            continue;
        }
        if let Some(foreman_snapshot) =
            foreman_snapshot_find(foreman_session, foreman_row.foreman_row_work)
        {
            foreman_jobs.push(foreman_snapshot_resolve(foreman_snapshot, foreman_row));
        } else {
            foreman_jobs.push(ForemanSnapshot {
                foreman_snapshot_work: foreman_row.foreman_row_work,
                foreman_snapshot_output: foreman_row.foreman_row_output.clone(),
                foreman_snapshot_stage: foreman_row.foreman_row_stage,
                foreman_snapshot_fraction: foreman_row.foreman_row_fraction,
                foreman_snapshot_message: foreman_row.foreman_row_message.clone(),
                foreman_snapshot_suspension: false,
                ..ForemanSnapshot::default()
            });
        }
    }
    if let Some(foreman_item) = foreman_entry.foreman_entry_item
        && !foreman_jobs
            .iter()
            .any(|foreman_snapshot| foreman_snapshot.foreman_snapshot_work == foreman_item)
        && let Some(foreman_snapshot) = foreman_snapshot_find(foreman_session, foreman_item)
    {
        foreman_jobs.push(foreman_snapshot.clone());
    }
    foreman_jobs
}

fn foreman_snapshot_resolve(
    foreman_snapshot: &ForemanSnapshot,
    foreman_row: &ForemanWorkRow,
) -> ForemanSnapshot {
    let mut foreman_job = foreman_snapshot.clone();
    if foreman_job.foreman_snapshot_output.is_empty() {
        foreman_job.foreman_snapshot_output = foreman_row.foreman_row_output.clone();
    }
    foreman_job
}

pub(super) fn foreman_stage_read(foreman_stage: WharfStage) -> ForemanStage {
    match foreman_stage {
        WharfStage::WharfStageAbsence => ForemanStage::ForemanStageAbsence,
        WharfStage::WharfStageEncoding => ForemanStage::ForemanStageEncoding,
        WharfStage::WharfStageExtract => ForemanStage::ForemanStageExtract,
        WharfStage::WharfStageAnalysis => ForemanStage::ForemanStageAnalysis,
        WharfStage::WharfStageTreatment => ForemanStage::ForemanStageTreatment,
        WharfStage::WharfMultiplexingStage => ForemanStage::ForemanStageMultiplex,
        WharfStage::WharfStageDuplicate => ForemanStage::ForemanStageDuplicate,
        WharfStage::WharfStageVerification => ForemanStage::ForemanStageVerification,
        WharfStage::WharfStageRepair => ForemanStage::ForemanStageRepair,
        WharfStage::WharfUnalteredStage => ForemanStage::ForemanStagePass,
    }
}

pub(super) fn foreman_host_build(foreman_detail: &str) -> ForemanFailure {
    ForemanFailure::ForemanFailureHost(alloc::string::String::from(foreman_detail))
}

pub(super) fn foreman_refusal_read(foreman_failure: DepotFailure) -> ForemanFailure {
    ForemanFailure::ForemanFailureRefusal(match foreman_failure {
        DepotFailure::DepotConflict => ForemanRefusal::ForemanRefusalConflict,
        DepotFailure::DepotCorruption => ForemanRefusal::ForemanRefusalEncoding,
        DepotFailure::DepotUnavailability => ForemanRefusal::ForemanRefusalSheet,
        DepotFailure::DepotUncertainty => ForemanRefusal::ForemanRefusalContention,
        DepotFailure::DepotExhaustion => ForemanRefusal::ForemanRefusalOccupancy,
        DepotFailure::DepotRefusal => ForemanRefusal::ForemanRefusalName,
    })
}

pub(super) fn foreman_ticket_build(
    foreman_revision: DepotStoredRevision,
    foreman_entry: &DepotStoredEntry,
) -> DepotTicket {
    DepotTicket {
        depot_revision: foreman_revision,
        depot_partition: foreman_entry.depot_partition,
        depot_work: foreman_entry.depot_item.wharf_identity,
        depot_admission: foreman_entry.depot_admission,
        depot_generation: foreman_entry.depot_generation,
        depot_owner: foreman_entry.depot_owner,
    }
}

pub(super) fn foreman_summary_build(foreman_snapshot: &DepotStoredSnapshot) -> ForemanSummary {
    let mut foreman_summary = ForemanSummary {
        foreman_summary_availability: true,
        foreman_summary_total: foreman_snapshot.depot_list.len(),
        ..ForemanSummary::default()
    };
    for foreman_entry in &foreman_snapshot.depot_list {
        let foreman_state = &foreman_entry.depot_item.wharf_run_state;
        match foreman_state.wharf_state {
            WharfState::WharfPendingState => {
                foreman_summary.foreman_summary_backlog += 1;
                foreman_summary.foreman_summary_remainder += 1;
            }
            WharfState::WharfStateRunning => {
                foreman_summary.foreman_summary_remainder += 1;
                let foreman_runner = match foreman_entry.depot_owner {
                    DepotStoredFact::DepotValue(foreman_owner) => foreman_owner.depot_runner,
                    DepotStoredFact::DepotUnknownState | DepotStoredFact::DepotAbsence => [0; 16],
                };
                foreman_summary
                    .foreman_summary_running
                    .push(ForemanWorkRow {
                        foreman_row_work: foreman_entry.depot_item.wharf_identity,
                        foreman_row_runner: foreman_runner,
                        foreman_row_output: foreman_entry.depot_item.wharf_output_name.clone(),
                        foreman_row_stage: foreman_stage_read(foreman_state.wharf_run_stage),
                        foreman_row_fraction: foreman_state.wharf_run_fraction,
                        foreman_row_message: foreman_state.wharf_run_message.clone(),
                    });
            }
            WharfState::WharfStateCompletion | WharfState::WharfPartialState => {
                foreman_summary.foreman_summary_completion += 1;
                foreman_summary.foreman_summary_success += 1;
            }
            WharfState::WharfStateFailure
            | WharfState::WharfUnresolvedState
            | WharfState::WharfStateBlockage
            | WharfState::WharfStateCancellation => {
                foreman_summary.foreman_summary_completion += 1;
            }
        }
    }
    foreman_summary
}

pub(super) fn foreman_claim_read(foreman_snapshot: &DepotStoredSnapshot) -> bool {
    foreman_snapshot.depot_list.iter().any(|foreman_entry| {
        foreman_entry.depot_item.wharf_run_state.wharf_state == WharfState::WharfPendingState
    })
}

pub(super) fn foreman_owners_read(
    foreman_snapshot: &DepotStoredSnapshot,
) -> Vec<(DepotTicket, SentinelIdentity)> {
    foreman_snapshot
        .depot_list
        .iter()
        .filter_map(|foreman_entry| {
            if foreman_entry.depot_item.wharf_run_state.wharf_state != WharfState::WharfStateRunning
            {
                return None;
            }
            let DepotStoredFact::DepotValue(foreman_owner) = foreman_entry.depot_owner else {
                return None;
            };
            Some((
                foreman_ticket_build(foreman_snapshot.depot_revision, foreman_entry),
                SentinelIdentity {
                    sentinel_pid: foreman_owner.depot_process,
                    sentinel_creation: foreman_owner.depot_creation,
                },
            ))
        })
        .collect()
}

pub(super) fn foreman_board_select(
    foreman_snapshot: &DepotStoredSnapshot,
    foreman_order: ForemanBoardOrder,
) -> Option<(Vec<DepotTicket>, DepotTransition)> {
    match foreman_order {
        ForemanBoardOrder::ForemanBoardCancellation(_, foreman_work) => Some((
            foreman_tickets_select(foreman_snapshot, &[foreman_work]),
            DepotTransition::DepotCancellationAction,
        )),
        ForemanBoardOrder::ForemanBoardDeletion => Some((
            foreman_clear_select(foreman_snapshot, false),
            DepotTransition::DepotRemovalAction,
        )),
        ForemanBoardOrder::ForemanBoardClearance => Some((
            foreman_clear_select(foreman_snapshot, true),
            DepotTransition::DepotRemovalAction,
        )),
        ForemanBoardOrder::ForemanBoardRenewal(foreman_list) => Some((
            foreman_tickets_select(foreman_snapshot, &foreman_list),
            DepotTransition::DepotRestartAction,
        )),
        ForemanBoardOrder::ForemanBoardRecall(foreman_list) => Some((
            foreman_tickets_select(foreman_snapshot, &foreman_list),
            DepotTransition::DepotCancellationAction,
        )),
        _ => None,
    }
}

fn foreman_clear_select(
    foreman_snapshot: &DepotStoredSnapshot,
    foreman_terminal: bool,
) -> Vec<DepotTicket> {
    foreman_snapshot
        .depot_list
        .iter()
        .filter(|foreman_entry| {
            let foreman_state = foreman_entry.depot_item.wharf_run_state.wharf_state;
            foreman_state != WharfState::WharfStateRunning
                && (!foreman_terminal || foreman_state != WharfState::WharfPendingState)
        })
        .map(|foreman_entry| foreman_ticket_build(foreman_snapshot.depot_revision, foreman_entry))
        .collect()
}

fn foreman_tickets_select(
    foreman_snapshot: &DepotStoredSnapshot,
    foreman_list: &[[u8; 16]],
) -> Vec<DepotTicket> {
    foreman_list
        .iter()
        .filter_map(|&foreman_work| {
            foreman_snapshot
                .depot_list
                .iter()
                .find(|foreman_entry| foreman_entry.depot_item.wharf_identity == foreman_work)
                .map(|foreman_entry| {
                    foreman_ticket_build(foreman_snapshot.depot_revision, foreman_entry)
                })
        })
        .collect()
}

pub(super) fn foreman_removal_select(
    foreman_snapshot: &DepotStoredSnapshot,
    foreman_list: &[[u8; 16]],
) -> Vec<Result<DepotTicket, ForemanItemRemoval>> {
    foreman_list
        .iter()
        .map(|&foreman_work| {
            let Some(foreman_entry) = foreman_snapshot
                .depot_list
                .iter()
                .find(|foreman_entry| foreman_entry.depot_item.wharf_identity == foreman_work)
            else {
                return Err(ForemanItemRemoval::ForemanItemAbsence);
            };
            if foreman_entry.depot_item.wharf_run_state.wharf_state == WharfState::WharfStateRunning
            {
                return Err(ForemanItemRemoval::ForemanItemHold);
            }
            Ok(foreman_ticket_build(
                foreman_snapshot.depot_revision,
                foreman_entry,
            ))
        })
        .collect()
}

pub(super) fn foreman_removal_read(foreman_result: Result<(), DepotFailure>) -> ForemanItemRemoval {
    match foreman_result {
        Ok(()) => ForemanItemRemoval::ForemanItemDeletion,
        Err(DepotFailure::DepotConflict) => ForemanItemRemoval::ForemanItemHold,
        Err(_) => ForemanItemRemoval::ForemanItemBlockage,
    }
}
