use super::contract::*;
use super::conversion::depot_revision_convert;
use crate::wharf::contract::{WharfItem, WharfMoment, WharfRunState, WharfState};
use DepotTransition::*;
use cadroue_domain::{
    depot::contract as domain,
    sentinel::contract::{SentinelEvidence, SentinelIdentity},
    waybill::contract::{WaybillMoment, WaybillState},
};

pub(super) fn depot_probe_select(
    depot_transition: &DepotTransition,
    depot_owner: DepotStoredFact<DepotStoredOwner>,
    depot_instance: Option<SentinelIdentity>,
) -> Option<SentinelIdentity> {
    match (depot_transition, depot_owner, depot_instance) {
        (
            DepotReleaseAction,
            DepotStoredFact::DepotValue(depot_stored_owner),
            Some(depot_current_instance),
        ) if depot_stored_owner.depot_process != depot_current_instance.sentinel_pid
            || depot_stored_owner.depot_creation != depot_current_instance.sentinel_creation =>
        {
            Some(SentinelIdentity {
                sentinel_pid: depot_stored_owner.depot_process,
                sentinel_creation: depot_stored_owner.depot_creation,
            })
        }
        _ => None,
    }
}

pub(super) fn depot_entry_find(
    depot_current: &domain::DepotSnapshot,
    depot_ticket: &DepotTicket,
) -> Result<usize, DepotFailure> {
    if depot_current.depot_revision != depot_revision_convert(depot_ticket.depot_revision) {
        return Err(DepotFailure::DepotConflict);
    }
    depot_current
        .depot_list
        .iter()
        .position(|depot_entry| depot_entry.depot_item.waybill_identity == depot_ticket.depot_work)
        .ok_or(DepotFailure::DepotConflict)
}

pub(super) fn depot_ticket_check(
    depot_entry: &domain::DepotEntry,
    depot_ticket: &DepotTicket,
    depot_owner: DepotStoredFact<DepotStoredOwner>,
    depot_transition: &DepotTransition,
) -> Result<(), DepotFailure> {
    if depot_entry.depot_partition != depot_ticket.depot_partition
        || depot_entry.depot_admission != depot_ticket.depot_admission
        || depot_entry.depot_generation != depot_ticket.depot_generation
        || depot_owner != depot_ticket.depot_owner
    {
        return Err(DepotFailure::DepotConflict);
    }
    let depot_state = depot_entry.depot_item.waybill_run_state.waybill_state;
    let depot_authority = match depot_owner {
        DepotStoredFact::DepotUnknownState => false,
        DepotStoredFact::DepotAbsence => match depot_transition {
            DepotClaimAction { .. } | DepotCancellationAction | DepotRejectionAction(_) => {
                depot_state == WaybillState::WaybillPendingState
            }
            DepotRemovalAction => depot_state != WaybillState::WaybillStateRunning,
            DepotRestartAction => matches!(
                depot_state,
                WaybillState::WaybillStateFailure
                    | WaybillState::WaybillUnresolvedState
                    | WaybillState::WaybillStateBlockage
                    | WaybillState::WaybillStateCancellation
            ),
            _ => false,
        },
        DepotStoredFact::DepotValue(_) => {
            depot_state == WaybillState::WaybillStateRunning
                && matches!(
                    depot_transition,
                    DepotRenewalAction(_)
                        | DepotReleaseAction
                        | DepotSettlementAction(_)
                        | DepotCancellationAction
                )
        }
    };
    if !depot_authority {
        return Err(DepotFailure::DepotRefusal);
    }
    Ok(())
}

pub(super) fn depot_owner_check(
    depot_owner: DepotStoredFact<DepotStoredOwner>,
    depot_instance: Option<SentinelIdentity>,
    depot_transition: &DepotTransition,
    depot_evidence: Option<SentinelEvidence>,
) -> Result<(), DepotFailure> {
    if let DepotStoredFact::DepotValue(depot_owner) = depot_owner {
        let depot_instance = depot_instance.ok_or(DepotFailure::DepotUnavailability)?;
        if depot_owner.depot_process == depot_instance.sentinel_pid
            && depot_owner.depot_creation == depot_instance.sentinel_creation
        {
            return Ok(());
        }
        if matches!(depot_transition, DepotReleaseAction) {
            return match depot_evidence {
                Some(SentinelEvidence::SentinelAbsence) => Ok(()),
                Some(SentinelEvidence::SentinelUncertainty) => Err(DepotFailure::DepotUncertainty),
                Some(SentinelEvidence::SentinelPresence) | None => Err(DepotFailure::DepotConflict),
            };
        }
        return Err(DepotFailure::DepotConflict);
    }
    Ok(())
}

pub(super) fn depot_entry_update(
    depot_entry: &mut domain::DepotEntry,
    depot_item: &mut WharfItem,
    depot_transition: DepotTransition,
    depot_revision: domain::DepotRevision,
    depot_instance: Option<SentinelIdentity>,
    depot_moment: WaybillMoment,
    depot_time: WharfMoment,
) -> Result<(), DepotFailure> {
    let depot_state = &mut depot_item.wharf_run_state;
    match depot_transition {
        DepotClaimAction {
            depot_runner,
            depot_measurement,
        } => {
            if let Some(depot_measurement) = depot_measurement {
                depot_item.wharf_merge_bytes = depot_measurement.wharf_merge_bytes;
                depot_item.wharf_source_bytes = depot_item
                    .wharf_merge_bytes
                    .first()
                    .copied()
                    .filter(|&depot_bytes| depot_bytes > 0);
                depot_item.wharf_source_media = depot_measurement.wharf_merge_media;
                depot_entry.depot_merge_seconds = depot_measurement.wharf_merge_seconds.map_or(
                    domain::DepotFact::DepotAbsence,
                    domain::DepotFact::DepotValue,
                );
            }
            let depot_instance = depot_instance.ok_or(DepotFailure::DepotUnavailability)?;
            depot_entry.depot_generation = depot_revision
                .depot_number
                .ok_or(DepotFailure::DepotExhaustion)?
                .get();
            depot_entry.depot_attempt = depot_attempt_read(depot_entry.depot_attempt)?;
            depot_entry.depot_owner = domain::DepotFact::DepotValue(domain::DepotOwner {
                depot_runner,
                depot_process: depot_instance.sentinel_pid,
                depot_creation: depot_instance.sentinel_creation,
                depot_renewal: depot_moment,
            });
            depot_entry.depot_phase =
                domain::DepotFact::DepotValue(domain::DepotPhase::DepotStartup);
            *depot_state = WharfRunState::default();
            depot_state.wharf_state = WharfState::WharfStateRunning;
            depot_state.wharf_run_time.wharf_start_time = Some(depot_time);
            return Ok(());
        }
        DepotRenewalAction(depot_output) => {
            let domain::DepotFact::DepotValue(depot_owner) = &mut depot_entry.depot_owner else {
                return Err(DepotFailure::DepotRefusal);
            };
            depot_owner.depot_renewal = depot_moment;
            depot_entry.depot_phase =
                domain::DepotFact::DepotValue(domain::DepotPhase::DepotEncoding);
            depot_item.wharf_output_path = depot_output;
            return Ok(());
        }
        DepotReleaseAction | DepotRestartAction => {
            depot_entry.depot_merge_seconds = domain::DepotFact::DepotAbsence;
            depot_entry.depot_output_fact = domain::DepotFact::DepotAbsence;
            if !depot_item.wharf_merge_sources.is_empty() {
                depot_item.wharf_source_media = None;
                depot_item.wharf_source_bytes = None;
                depot_item.wharf_merge_bytes.clear();
                depot_entry.depot_source_fact = domain::DepotFact::DepotAbsence;
            }
            *depot_state = WharfRunState::default();
        }
        DepotSettlementAction(mut depot_settlement) => {
            if let Some((depot_output, depot_name)) = depot_settlement.depot_publication.take() {
                depot_item.wharf_output_path = depot_output;
                depot_item.wharf_output_name = depot_name;
            }
            depot_settlement_apply(depot_state, depot_settlement)?;
            depot_state.wharf_run_time.wharf_finish_time = Some(depot_time);
        }
        DepotRejectionAction(depot_progress) => {
            depot_settlement_apply(
                depot_state,
                DepotSettlement {
                    depot_outcome: DepotOutcome::DepotFailureResult,
                    depot_progress,
                    depot_bytes: None,
                    depot_media: None,
                    depot_code: None,
                    depot_publication: None,
                },
            )?;
            depot_state.wharf_run_time.wharf_finish_time = Some(depot_time);
            depot_entry.depot_attempt = depot_attempt_read(depot_entry.depot_attempt)?;
        }
        DepotCancellationAction => {
            depot_state.wharf_state = WharfState::WharfStateCancellation;
            depot_state.wharf_run_time.wharf_finish_time = Some(depot_time);
        }
        DepotRemovalAction => return Err(DepotFailure::DepotRefusal),
    }
    depot_entry.depot_owner = domain::DepotFact::DepotAbsence;
    depot_entry.depot_phase = domain::DepotFact::DepotAbsence;
    Ok(())
}

fn depot_attempt_read(
    depot_attempt: domain::DepotFact<u32>,
) -> Result<domain::DepotFact<u32>, DepotFailure> {
    use domain::DepotFact::{DepotAbsence, DepotUnknownState, DepotValue};
    match depot_attempt {
        DepotValue(depot_count) => depot_count
            .checked_add(1)
            .map(DepotValue)
            .ok_or(DepotFailure::DepotExhaustion),
        DepotAbsence => Ok(DepotValue(1)),
        DepotUnknownState => Ok(DepotUnknownState),
    }
}

fn depot_stage_apply(
    depot_state: &mut WharfRunState,
    depot_progress: DepotProgress,
) -> Result<(), DepotFailure> {
    if !(0.0..=1.0).contains(&depot_progress.depot_fraction) {
        return Err(DepotFailure::DepotRefusal);
    }
    depot_state.wharf_run_stage = depot_progress.depot_stage;
    depot_state.wharf_run_fraction = depot_progress.depot_fraction;
    depot_state.wharf_run_message = depot_progress.depot_message;
    Ok(())
}

fn depot_settlement_apply(
    depot_state: &mut WharfRunState,
    depot_settlement: DepotSettlement,
) -> Result<(), DepotFailure> {
    depot_stage_apply(depot_state, depot_settlement.depot_progress)?;
    depot_state.wharf_state = match depot_settlement.depot_outcome {
        DepotOutcome::DepotCompletionResult => {
            if !depot_settlement
                .depot_bytes
                .is_some_and(|depot_bytes| depot_bytes > 0)
            {
                return Err(DepotFailure::DepotRefusal);
            }
            depot_state.wharf_run_fraction = 1.0;
            WharfState::WharfStateCompletion
        }
        DepotOutcome::DepotPartialResult => WharfState::WharfPartialState,
        DepotOutcome::DepotUnresolvedResult => WharfState::WharfUnresolvedState,
        DepotOutcome::DepotFailureResult => WharfState::WharfStateFailure,
        DepotOutcome::DepotBlockageResult => WharfState::WharfStateBlockage,
    };
    depot_state.wharf_run_bytes = depot_settlement.depot_bytes;
    depot_state.wharf_run_media = depot_settlement.depot_media;
    depot_state.wharf_run_code = depot_settlement.depot_code;
    Ok(())
}

pub(super) fn depot_paths_read(
    depot_snapshot: &domain::DepotSnapshot,
    depot_work: [u8; 16],
) -> impl Iterator<Item = &str> {
    depot_snapshot
        .depot_list
        .iter()
        .map(|depot_entry| &depot_entry.depot_item)
        .filter(|depot_item| {
            matches!(
                depot_item.waybill_run_state.waybill_state,
                WaybillState::WaybillPendingState | WaybillState::WaybillStateRunning
            )
        })
        .flat_map(move |depot_item| {
            core::iter::once(&depot_item.waybill_source)
                .chain(&depot_item.waybill_merge_sources)
                .chain(
                    (depot_item.waybill_identity != depot_work)
                        .then_some(&depot_item.waybill_output_path),
                )
        })
        .filter(|depot_path| !depot_path.is_empty())
        .map(|depot_path| depot_path.as_str())
}
