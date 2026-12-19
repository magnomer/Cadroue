use alloc::vec::Vec;

use cadroue_workbench::foreman::contract::{
    ForemanCause, ForemanCaution, ForemanExit, ForemanFailure, ForemanFault, ForemanPrompt,
    ForemanRefusal, ForemanSnapshot, ForemanStage, ForemanVerdict,
};
use cadroue_workbench::roster::contract::RosterOverview;

use crate::foreman::contract::{
    ForemanExitView, ForemanFaultView, ForemanGateReply, ForemanRefusalView, ForemanSnapshotView,
    ForemanStatusView,
};

pub(super) fn foreman_reply_build(
    foreman_verdict: &ForemanVerdict,
) -> (u8, ForemanGateReply, Option<&str>) {
    let foreman_code = foreman_code_convert(foreman_verdict);
    let foreman_detail = foreman_detail_read(foreman_verdict);
    let mut foreman_reply = ForemanGateReply {
        foreman_detail_presence: u8::from(foreman_detail.is_some()),
        ..ForemanGateReply::default()
    };
    match foreman_verdict {
        ForemanVerdict::ForemanConfirmation(ForemanPrompt::ForemanCancelPrompt {
            foreman_prompt_count,
            foreman_prompt_stamp,
            ..
        }) => {
            foreman_reply.foreman_stamp = *foreman_prompt_stamp;
            foreman_reply.foreman_count = *foreman_prompt_count;
        }
        ForemanVerdict::ForemanConfirmation(ForemanPrompt::ForemanBatchPrompt {
            foreman_prompt_count,
        }) => {
            foreman_reply.foreman_count = *foreman_prompt_count;
        }
        ForemanVerdict::ForemanAdvisory(foreman_tally) => {
            foreman_reply.foreman_total = foreman_tally.foreman_removal_total;
            foreman_reply.foreman_deletion = foreman_tally.foreman_removal_deletion;
            foreman_reply.foreman_hold = foreman_tally.foreman_removal_hold;
            foreman_reply.foreman_blockage = foreman_tally.foreman_removal_blockage;
        }
        _ => {}
    }
    (foreman_code, foreman_reply, foreman_detail)
}

pub(super) fn foreman_snapshot_build(
    foreman_overview: &RosterOverview,
) -> Vec<ForemanSnapshotView> {
    foreman_overview
        .roster_overview_status
        .foreman_status_jobs
        .iter()
        .map(foreman_snapshot_convert)
        .collect()
}

pub(super) fn foreman_status_build(
    foreman_overview: &RosterOverview,
    foreman_snapshots: &[ForemanSnapshotView],
) -> ForemanStatusView {
    let foreman_status = &foreman_overview.roster_overview_status;
    let (foreman_name_presence, foreman_name_bytes, foreman_name_length) =
        foreman_string_split(foreman_overview.roster_overview_name.as_deref());
    let foreman_tab_presence = u8::from(foreman_status.foreman_status_tab.is_some());
    let foreman_ordinal_presence = u8::from(foreman_overview.roster_overview_ordinal.is_some());
    let foreman_ordinal = foreman_overview.roster_overview_ordinal.unwrap_or(0);
    let foreman_caution = foreman_status
        .foreman_status_caution
        .map_or(0, foreman_caution_convert);
    ForemanStatusView {
        foreman_stations: foreman_status.foreman_status_stations,
        foreman_availability: u8::from(foreman_status.foreman_status_availability),
        foreman_total: foreman_status.foreman_status_total,
        foreman_completion: foreman_status.foreman_status_completion,
        foreman_backlog: foreman_status.foreman_status_backlog,
        foreman_name_bytes,
        foreman_name_length,
        foreman_snapshot_items: foreman_snapshots.as_ptr(),
        foreman_snapshot_count: foreman_snapshots.len(),
        foreman_fault: foreman_fault_build(foreman_status.foreman_status_fault.as_ref()),
        foreman_ordinal,
        foreman_station: foreman_status.foreman_status_station,
        foreman_presence: 1,
        foreman_tab_presence,
        foreman_running: u8::from(foreman_status.foreman_status_running),
        foreman_respite: u8::from(foreman_status.foreman_status_respite),
        foreman_suspension: u8::from(foreman_status.foreman_status_suspension),
        foreman_automation: u8::from(foreman_status.foreman_status_automation),
        foreman_removal: u8::from(foreman_overview.roster_overview_removal),
        foreman_name_presence,
        foreman_ordinal_presence,
        foreman_caution,
    }
}

pub(super) fn foreman_status_create() -> ForemanStatusView {
    let foreman_snapshots: &[ForemanSnapshotView] = &[];
    ForemanStatusView {
        foreman_stations: 0,
        foreman_availability: 0,
        foreman_total: 0,
        foreman_completion: 0,
        foreman_backlog: 0,
        foreman_name_bytes: "".as_ptr(),
        foreman_name_length: 0,
        foreman_snapshot_items: foreman_snapshots.as_ptr(),
        foreman_snapshot_count: 0,
        foreman_fault: foreman_fault_create(),
        foreman_ordinal: 0,
        foreman_station: [0u8; 16],
        foreman_presence: 0,
        foreman_tab_presence: 0,
        foreman_running: 0,
        foreman_respite: 0,
        foreman_suspension: 0,
        foreman_automation: 0,
        foreman_removal: 0,
        foreman_name_presence: 0,
        foreman_ordinal_presence: 0,
        foreman_caution: 0,
    }
}

fn foreman_snapshot_convert(foreman_snapshot: &ForemanSnapshot) -> ForemanSnapshotView {
    ForemanSnapshotView {
        foreman_output_bytes: foreman_snapshot.foreman_snapshot_output.as_ptr(),
        foreman_output_length: foreman_snapshot.foreman_snapshot_output.len(),
        foreman_fraction: foreman_snapshot.foreman_snapshot_fraction,
        foreman_message_bytes: foreman_snapshot.foreman_snapshot_message.as_ptr(),
        foreman_message_length: foreman_snapshot.foreman_snapshot_message.len(),
        foreman_stage: foreman_stage_convert(foreman_snapshot.foreman_snapshot_stage),
    }
}

fn foreman_fault_build(foreman_fault: Option<&ForemanFault>) -> ForemanFaultView {
    let Some(foreman_fault) = foreman_fault else {
        return foreman_fault_create();
    };
    let mut foreman_view = foreman_fault_create();
    foreman_view.foreman_presence = 1;
    match &foreman_fault.foreman_fault_cause {
        ForemanCause::ForemanPreviewCause(foreman_refusal) => {
            foreman_view.foreman_cause_kind = 3;
            foreman_view.foreman_cause_refusal = foreman_refusal_build(foreman_refusal);
        }
        ForemanCause::ForemanSettlementCause(foreman_detail)
        | ForemanCause::ForemanExecutionCause(foreman_detail)
        | ForemanCause::ForemanCleanupCause(foreman_detail) => {
            foreman_view.foreman_cause_kind = match &foreman_fault.foreman_fault_cause {
                ForemanCause::ForemanSettlementCause(_) => 5,
                ForemanCause::ForemanExecutionCause(_) => 6,
                _ => 7,
            };
            foreman_view.foreman_cause_refusal.foreman_detail_presence = 1;
            foreman_view.foreman_cause_refusal.foreman_detail_bytes = foreman_detail.as_ptr();
            foreman_view.foreman_cause_refusal.foreman_detail_length = foreman_detail.len();
        }
        ForemanCause::ForemanClaimCause(_) | ForemanCause::ForemanReleaseCause(_) => {}
    }
    foreman_view.foreman_exit = foreman_exit_build(foreman_fault.foreman_fault_exit.as_ref());
    foreman_view
}

fn foreman_exit_build(foreman_exit: Option<&ForemanExit>) -> ForemanExitView {
    match foreman_exit {
        Some(foreman_exit) => {
            let (foreman_symbol_presence, foreman_symbol_bytes, foreman_symbol_length) =
                foreman_string_split(foreman_exit.foreman_exit_symbol.as_deref());
            ForemanExitView {
                foreman_exit_presence: 1,
                foreman_exit_code: foreman_exit.foreman_exit_code,
                foreman_key_bytes: foreman_exit.foreman_exit_key.as_ptr(),
                foreman_key_length: foreman_exit.foreman_exit_key.len(),
                foreman_symbol_presence,
                foreman_symbol_bytes,
                foreman_symbol_length,
                foreman_exit_visibility: u8::from(foreman_exit.foreman_exit_visibility),
            }
        }
        None => foreman_exit_create(),
    }
}

const fn foreman_exit_create() -> ForemanExitView {
    ForemanExitView {
        foreman_exit_presence: 0,
        foreman_exit_code: 0,
        foreman_key_bytes: "".as_ptr(),
        foreman_key_length: 0,
        foreman_symbol_presence: 0,
        foreman_symbol_bytes: "".as_ptr(),
        foreman_symbol_length: 0,
        foreman_exit_visibility: 0,
    }
}

const fn foreman_fault_create() -> ForemanFaultView {
    ForemanFaultView {
        foreman_cause_refusal: foreman_refusal_create(),
        foreman_exit: foreman_exit_create(),
        foreman_presence: 0,
        foreman_cause_kind: 0,
    }
}

const fn foreman_refusal_create() -> ForemanRefusalView {
    ForemanRefusalView {
        foreman_detail_bytes: "".as_ptr(),
        foreman_detail_length: 0,
        foreman_kind: 0,
        foreman_detail_presence: 0,
    }
}

fn foreman_refusal_split(foreman_refusal: &ForemanRefusal) -> (u8, Option<&str>) {
    match foreman_refusal {
        ForemanRefusal::ForemanRefusalName => (3, None),
        ForemanRefusal::ForemanRefusalEncoding => (4, None),
        ForemanRefusal::ForemanRefusalSheet => (5, None),
        ForemanRefusal::ForemanRefusalConflict => (6, None),
        ForemanRefusal::ForemanRefusalContention => (7, None),
        ForemanRefusal::ForemanRefusalOccupancy => (8, None),
    }
}

fn foreman_refusal_build(foreman_refusal: &ForemanRefusal) -> ForemanRefusalView {
    let (foreman_kind, foreman_detail) = foreman_refusal_split(foreman_refusal);
    let (foreman_detail_presence, foreman_detail_bytes, foreman_detail_length) =
        foreman_string_split(foreman_detail);
    ForemanRefusalView {
        foreman_detail_bytes,
        foreman_detail_length,
        foreman_kind,
        foreman_detail_presence,
    }
}

fn foreman_string_split(foreman_string: Option<&str>) -> (u8, *const u8, usize) {
    match foreman_string {
        Some(foreman_string) => (1, foreman_string.as_ptr(), foreman_string.len()),
        None => (0, "".as_ptr(), 0),
    }
}

fn foreman_detail_read(foreman_verdict: &ForemanVerdict) -> Option<&str> {
    match foreman_verdict {
        ForemanVerdict::ForemanConfirmation(ForemanPrompt::ForemanCancelPrompt {
            foreman_prompt_name,
            ..
        }) => foreman_prompt_name.as_deref(),
        ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureHost(foreman_detail)) => {
            Some(foreman_detail.as_str())
        }
        ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureRefusal(foreman_refusal)) => {
            foreman_refusal_split(foreman_refusal).1
        }
        _ => None,
    }
}

const fn foreman_stage_convert(foreman_stage: ForemanStage) -> u8 {
    match foreman_stage {
        ForemanStage::ForemanStageAbsence => 0,
        ForemanStage::ForemanStageEncoding => 1,
        ForemanStage::ForemanStageExtract => 2,
        ForemanStage::ForemanStageAnalysis => 3,
        ForemanStage::ForemanStageTreatment => 4,
        ForemanStage::ForemanStageMultiplex => 5,
        ForemanStage::ForemanStageDuplicate => 6,
        ForemanStage::ForemanStageVerification => 7,
        ForemanStage::ForemanStageRepair => 8,
        ForemanStage::ForemanStagePass => 9,
    }
}

const fn foreman_caution_convert(foreman_caution: ForemanCaution) -> u8 {
    match foreman_caution {
        ForemanCaution::ForemanCautionRespite => 1,
    }
}

fn foreman_code_convert(foreman_verdict: &ForemanVerdict) -> u8 {
    match foreman_verdict {
        ForemanVerdict::ForemanAcceptance => 1,
        ForemanVerdict::ForemanConfirmation(foreman_prompt) => match foreman_prompt {
            ForemanPrompt::ForemanCancelPrompt { .. } => 2,
            ForemanPrompt::ForemanDeletePrompt {
                foreman_prompt_activity: false,
            } => 3,
            ForemanPrompt::ForemanDeletePrompt {
                foreman_prompt_activity: true,
            } => 4,
            ForemanPrompt::ForemanClearancePrompt => 5,
            ForemanPrompt::ForemanBatchPrompt { .. } => 6,
        },
        ForemanVerdict::ForemanAdvisory(_) => 7,
        ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureHost(_)) => 8,
        ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureStation) => 9,
        ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureRefusal(foreman_refusal)) => {
            foreman_refusal_split(foreman_refusal).0 + 9
        }
    }
}
