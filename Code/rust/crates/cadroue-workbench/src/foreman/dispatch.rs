use alloc::{string::String, sync::Arc};
use cadroue_application::marshal::contract::{MarshalAnswer, MarshalToken, MarshalWake};
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_application::depot::contract::{
    DepotStoredFact, DepotStoredPriority, DepotStoredSnapshot, DepotTicket, DepotTransition,
};
use cadroue_application::job::contract::JobExecution;
use cadroue_application::wharf::contract::{WharfKind, WharfState, WharfTarget};

use super::contract::*;
use super::{runner, session, view};

pub(super) fn foreman_work_select(
    foreman: &ForemanSession,
    foreman_station: [u8; 16],
    foreman_snapshot: DepotStoredSnapshot,
) -> Option<ForemanAttemptOrder> {
    let foreman_entry = session::foreman_station_find(foreman, foreman_station)?;
    if foreman_entry.foreman_entry_token.is_some() || foreman_entry.foreman_entry_respite {
        return None;
    }
    let foreman_candidate = foreman_snapshot
        .depot_list
        .into_iter()
        .filter(|foreman_item| {
            foreman_item.depot_item.wharf_run_state.wharf_state == WharfState::WharfPendingState
                && !foreman.foreman_stations.iter().any(|foreman_station| {
                    foreman_station.foreman_entry_item
                        == Some(foreman_item.depot_item.wharf_identity)
                })
        })
        .min_by_key(|foreman_item| {
            let foreman_priority = matches!(
                foreman_item.depot_metadata.depot_priority,
                DepotStoredFact::DepotValue(DepotStoredPriority::DepotHighPriority)
            );
            (!foreman_priority, foreman_item.depot_admission)
        })?;
    let foreman_ticket =
        view::foreman_ticket_build(foreman_snapshot.depot_revision, &foreman_candidate);
    let foreman_item = foreman_candidate.depot_item;
    Some(ForemanAttemptOrder {
        foreman_order_work: foreman_item.wharf_identity,
        foreman_order_runner: foreman_entry.foreman_entry_runner,
        foreman_order_probe: Default::default(),
        foreman_order_encoder: Default::default(),
        foreman_order_repair: foreman_item.wharf_kind == WharfKind::WharfKindFix,
        foreman_order_execution: JobExecution {
            job_execution_item: foreman_item.clone(),
            job_execution_level: foreman.foreman_option.preference_format_level.clone(),
        },
        foreman_order_item: foreman_item,
        foreman_order_target: WharfTarget::default(),
        foreman_order_ticket: foreman_ticket,
    })
}

pub(super) fn foreman_order_prepare(
    foreman_order: &mut ForemanAttemptOrder,
    foreman_stem: String,
    foreman_extension: String,
    foreman_encoder: String,
    foreman_probe: String,
) {
    foreman_order.foreman_order_target.wharf_target_base = foreman_stem;
    foreman_order.foreman_order_target.wharf_target_extension = foreman_extension;
    foreman_order.foreman_order_encoder = foreman_encoder;
    foreman_order.foreman_order_probe = foreman_probe;
}

pub(super) fn foreman_task_cancel(foreman: &ForemanSession, foreman_token: u64) -> bool {
    if let Some(foreman_task) = foreman
        .foreman_task_list
        .iter()
        .find(|foreman_task| foreman_task.foreman_task_key == foreman_token)
    {
        foreman_task
            .foreman_task_halt
            .store(true, Ordering::Release);
        return true;
    }
    false
}

pub(super) fn foreman_task_run(
    foreman: ForemanSession,
    foreman_station: [u8; 16],
    foreman_token: u64,
    foreman_order: ForemanAttemptOrder,
    foreman_halt: Arc<AtomicBool>,
) -> ForemanAttemptSummary {
    let foreman_work = foreman_order.foreman_order_work;
    let foreman_item = &foreman_order.foreman_order_item;
    let foreman_duration = if foreman_item.wharf_end > foreman_item.wharf_origin {
        (foreman_item.wharf_end - foreman_item.wharf_origin) as f64 / 10.0
    } else {
        foreman_item
            .wharf_source_media
            .as_ref()
            .and_then(|foreman_source| foreman_source.wharf_media_duration)
            .map_or(0.0, |foreman_span| foreman_span as f64 / 1000.0)
            - foreman_item.wharf_origin as f64 / 10.0
    };
    super::foreman_attempt_run(
        &foreman,
        &foreman_order,
        &|| foreman_halt.load(Ordering::Acquire),
        &mut |foreman_stage, foreman_label, foreman_seconds| {
            let Some(foreman_microseconds) = foreman_label
                .strip_prefix("out_time_us=")
                .and_then(|foreman_time| foreman_time.trim().parse::<u64>().ok())
            else {
                return;
            };
            let foreman_duration = if foreman_item.wharf_kind == WharfKind::WharfKindCombination {
                foreman_seconds.unwrap_or_default() * 1_000_000.0
            } else {
                foreman_duration
            };
            let foreman_fraction = if foreman_duration > 0.0 {
                (foreman_microseconds as f64 / foreman_duration).min(1.0)
            } else {
                0.0
            };
            (foreman.foreman_wake)(
                foreman_station,
                foreman_token,
                ForemanRunnerNotice::ForemanAdvanceNotice(ForemanAdvance {
                    foreman_advance_work: foreman_work,
                    foreman_advance_stage: view::foreman_stage_read(foreman_stage),
                    foreman_advance_fraction: foreman_fraction,
                }),
            );
        },
    )
}

pub(super) fn foreman_auto_start(foreman: &mut ForemanSession) {
    if let Some(foreman_station) = foreman
        .foreman_stations
        .iter()
        .find(|foreman_entry| {
            foreman_entry.foreman_entry_auto
                && !foreman_entry.foreman_entry_respite
                && !foreman_entry.foreman_entry_running
        })
        .map(|foreman_entry| foreman_entry.foreman_entry_id)
    {
        foreman_dispatch_record(foreman, foreman_station);
    }
}

pub(super) fn foreman_dispatch_record(foreman: &mut ForemanSession, foreman_station: [u8; 16]) {
    if let ForemanVerdict::ForemanFailure(foreman_failure) =
        super::foreman_dispatch_start(foreman, foreman_station)
    {
        foreman_failure_record(foreman, foreman_station, foreman_failure);
    }
}

fn foreman_failure_record(
    foreman: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_failure: ForemanFailure,
) {
    let Some(foreman_cause) = foreman_cause_read(&foreman_failure) else {
        return;
    };
    let Some(foreman_entry) = session::foreman_station_select(foreman, foreman_station) else {
        return;
    };
    if foreman_entry.foreman_entry_fault.is_none() {
        foreman_entry.foreman_entry_fault = Some(ForemanFault {
            foreman_fault_cause: foreman_cause,
            foreman_fault_aftermath: None,
            foreman_fault_exit: None,
        });
    }
    session::foreman_board_record(foreman, Some(foreman_station));
}

pub(super) fn foreman_dispatch_apply(
    foreman: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_token: u64,
    foreman_work: [u8; 16],
) {
    if let Some(foreman_entry) = session::foreman_station_select(foreman, foreman_station) {
        foreman_entry.foreman_entry_token = Some(foreman_token);
        foreman_entry.foreman_entry_running = true;
        foreman_entry.foreman_entry_fault = None;
    }
    let _ = runner::foreman_runner_apply(
        foreman,
        foreman_token,
        ForemanRunnerNotice::ForemanRunningNotice(foreman_work),
    );
}

pub(super) fn foreman_task_create(
    foreman: &ForemanSession,
    foreman_id: [u8; 16],
    foreman_token: u64,
) -> (
    ForemanSession,
    MarshalWake<ForemanAttemptSummary>,
    Arc<AtomicBool>,
) {
    let foreman_wake = Arc::clone(&foreman.foreman_wake);
    let foreman_suspension = foreman.foreman_option.preference_failure_suspension;
    let foreman_worker = session::foreman_create(
        foreman.foreman_option.clone(),
        Default::default(),
        Arc::clone(&foreman.foreman_supply),
        Arc::clone(&foreman_wake),
    );
    let foreman_delivery: MarshalWake<ForemanAttemptSummary> =
        Arc::new(move |_, foreman_answer| {
            let (foreman_state_respite, foreman_state_fault, foreman_state_output) =
                foreman_fault_build(foreman_answer, foreman_suspension);
            foreman_wake(
                foreman_id,
                foreman_token,
                ForemanRunnerNotice::ForemanStateNotice(ForemanRunnerState {
                    foreman_state_running: false,
                    foreman_state_respite,
                    foreman_state_item: None,
                    foreman_state_fault,
                    foreman_state_output,
                }),
            );
        });
    (
        foreman_worker,
        foreman_delivery,
        Arc::new(AtomicBool::new(false)),
    )
}

pub(super) struct ForemanTask {
    pub(super) foreman_task_key: u64,
    pub(super) foreman_task_token: MarshalToken,
    pub(super) foreman_task_halt: Arc<AtomicBool>,
    foreman_task_ticket: DepotTicket,
    foreman_task_removal: bool,
}

pub(super) fn foreman_task_record(
    foreman: &mut ForemanSession,
    foreman_task_key: u64,
    foreman_task_token: MarshalToken,
    foreman_task_halt: Arc<AtomicBool>,
    foreman_task_ticket: DepotTicket,
) {
    foreman.foreman_task_list.push(ForemanTask {
        foreman_task_key,
        foreman_task_token,
        foreman_task_halt,
        foreman_task_ticket,
        foreman_task_removal: false,
    });
}

pub(super) fn foreman_removal_prepare(foreman: &mut ForemanSession) {
    for foreman_task in &mut foreman.foreman_task_list {
        foreman_task.foreman_task_removal = true;
        foreman_task
            .foreman_task_halt
            .store(true, Ordering::Release);
    }
}

pub(super) fn foreman_task_finish(
    foreman: &mut ForemanSession,
    foreman_token: u64,
) -> Option<MarshalToken> {
    let foreman_index = foreman
        .foreman_task_list
        .iter()
        .position(|foreman_task| foreman_task.foreman_task_key == foreman_token)?;
    let foreman_task = foreman.foreman_task_list.swap_remove(foreman_index);
    if foreman_task.foreman_task_removal {
        foreman_task_remove(foreman, foreman_task.foreman_task_ticket);
    }
    super::foreman_summary_read(foreman);
    Some(foreman_task.foreman_task_token)
}

fn foreman_task_remove(foreman: &ForemanSession, foreman_ticket: DepotTicket) {
    let Ok(foreman_snapshot) = super::foreman_snapshot_load(foreman) else {
        return;
    };
    let Some(foreman_entry) = foreman_snapshot.depot_list.iter().find(|foreman_entry| {
        foreman_entry.depot_item.wharf_identity == foreman_ticket.depot_work
            && foreman_entry.depot_partition == foreman_ticket.depot_partition
            && foreman_entry.depot_admission == foreman_ticket.depot_admission
            && !matches!(
                foreman_entry.depot_item.wharf_run_state.wharf_state,
                WharfState::WharfStateRunning | WharfState::WharfPendingState
            )
    }) else {
        return;
    };
    let mut foreman_revision = foreman_snapshot.depot_revision;
    let foreman_current = view::foreman_ticket_build(foreman_revision, foreman_entry);
    let _ = super::foreman_ticket_run(
        foreman,
        &mut foreman_revision,
        foreman_current,
        DepotTransition::DepotRemovalAction,
    );
}

fn foreman_cause_read(foreman_failure: &ForemanFailure) -> Option<ForemanCause> {
    match foreman_failure {
        ForemanFailure::ForemanFailureHost(foreman_detail) => {
            Some(ForemanCause::ForemanExecutionCause(foreman_detail.clone()))
        }
        ForemanFailure::ForemanFailureRefusal(foreman_refusal) => {
            Some(ForemanCause::ForemanPreviewCause(foreman_refusal.clone()))
        }
        ForemanFailure::ForemanFailureStation => None,
    }
}

fn foreman_fault_build(
    foreman_answer: MarshalAnswer<ForemanAttemptSummary>,
    foreman_suspension: bool,
) -> (bool, Option<ForemanFault>, Option<String>) {
    let (foreman_respite, foreman_cause, foreman_fault_exit, foreman_output) = match foreman_answer
    {
        MarshalAnswer::MarshalAnswerPanic => (
            foreman_suspension,
            ForemanCause::ForemanExecutionCause("worker panicked".into()),
            None,
            None,
        ),
        MarshalAnswer::MarshalAnswerCancellation => (
            false,
            ForemanCause::ForemanExecutionCause("worker cancelled".into()),
            None,
            None,
        ),
        MarshalAnswer::MarshalAnswerValue(foreman_summary) => {
            let foreman_respite = foreman_summary.foreman_summary_suspension;
            let foreman_output = Some(foreman_summary.foreman_summary_output);
            let foreman_exit = foreman_summary
                .foreman_summary_code
                .map(super::foreman_exit_read)
                .map(|foreman_reading| ForemanExit {
                    foreman_exit_code: foreman_reading.job_exit_code,
                    foreman_exit_key: foreman_reading.job_exit_key,
                    foreman_exit_symbol: foreman_reading.job_exit_symbol,
                    foreman_exit_visibility: foreman_reading.job_exit_visibility,
                });
            let mut foreman_detail = foreman_summary.foreman_summary_fault.unwrap_or_default();
            for foreman_cleanup in &foreman_summary.foreman_summary_leftover {
                if !foreman_detail.is_empty() {
                    foreman_detail.push('\n');
                }
                foreman_detail.push_str(&foreman_cleanup.wharf_cleanup_path);
                foreman_detail.push_str(": ");
                foreman_detail.push_str(&foreman_cleanup.wharf_cleanup_reason);
            }
            let foreman_cause = match foreman_summary.foreman_summary_decision {
                ForemanAttemptDecision::ForemanSettlementFailure(mut foreman_reason) => {
                    if !foreman_detail.is_empty() {
                        foreman_reason.push('\n');
                        foreman_reason.push_str(&foreman_detail);
                    }
                    ForemanCause::ForemanSettlementCause(foreman_reason)
                }
                _ if !foreman_summary.foreman_summary_leftover.is_empty() => {
                    ForemanCause::ForemanCleanupCause(foreman_detail)
                }
                ForemanAttemptDecision::ForemanAttemptFailure(foreman_reason) => {
                    ForemanCause::ForemanExecutionCause(foreman_reason)
                }
                ForemanAttemptDecision::ForemanAttemptBlockage
                | ForemanAttemptDecision::ForemanAttemptRejection
                | ForemanAttemptDecision::ForemanAttemptTurn(_) => {
                    ForemanCause::ForemanExecutionCause(foreman_detail)
                }
                ForemanAttemptDecision::ForemanAttemptCompletion
                | ForemanAttemptDecision::ForemanPartialResult
                | ForemanAttemptDecision::ForemanAttemptCancellation => {
                    return (foreman_respite, None, foreman_output);
                }
            };
            (foreman_respite, foreman_cause, foreman_exit, foreman_output)
        }
    };
    let foreman_fault = ForemanFault {
        foreman_fault_cause: foreman_cause,
        foreman_fault_aftermath: None,
        foreman_fault_exit,
    };
    (foreman_respite, Some(foreman_fault), foreman_output)
}
