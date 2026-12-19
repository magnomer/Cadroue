use alloc::string::String;

use cadroue_application::dock::contract::{DockPlacement, DockVerification};
use cadroue_application::job::contract::JobStageResult;
use cadroue_application::mender::contract::MenderSalvageAnswer;
use cadroue_application::preference::contract::PreferenceSnapshot;
use cadroue_application::wharf::contract::WharfState;

use crate::foreman::contract::{
    ForemanAttemptDecision, ForemanAttemptPlan, ForemanAttemptSignal, ForemanAttemptState,
    ForemanUnit,
};

const FOREMAN_ATTEMPT_SEQUENCE: &[ForemanUnit] = &[
    ForemanUnit::ForemanUnitPreparation,
    ForemanUnit::ForemanUnitOpening,
    ForemanUnit::ForemanUnitAllocation,
    ForemanUnit::ForemanUnitRegistration,
    ForemanUnit::ForemanUnitEncoding,
    ForemanUnit::ForemanUnitPlacement,
    ForemanUnit::ForemanUnitVerification,
    ForemanUnit::ForemanUnitSalvage,
    ForemanUnit::ForemanUnitSettlement,
    ForemanUnit::ForemanUnitClearance,
];

const FOREMAN_ATTEMPT_FALLBACK: &[ForemanUnit] = &[
    ForemanUnit::ForemanUnitSalvage,
    ForemanUnit::ForemanUnitClearance,
    ForemanUnit::ForemanUnitFailure,
];

pub(super) fn foreman_plan_create(foreman_preference: &PreferenceSnapshot) -> ForemanAttemptPlan {
    ForemanAttemptPlan {
        foreman_attempt_suspension: foreman_preference.preference_failure_suspension,
        foreman_retry_status: foreman_preference.preference_retry_status,
        foreman_attempt_limit: if foreman_preference.preference_retry_status {
            foreman_preference.preference_retry_maximum.clamp(0, 10)
        } else {
            0
        },
    }
}

pub(super) fn foreman_attempt_create(foreman_work: [u8; 16]) -> ForemanAttemptState {
    ForemanAttemptState {
        foreman_attempt_work: foreman_work,
        ..ForemanAttemptState::default()
    }
}

pub(super) fn foreman_attempt_apply(
    foreman_state: &mut ForemanAttemptState,
    foreman_signal: ForemanAttemptSignal,
) -> ForemanAttemptDecision {
    if matches!(
        foreman_signal,
        ForemanAttemptSignal::ForemanAttemptCancellation
    ) {
        foreman_state.foreman_attempt_cancellation = true;
    }
    if foreman_state.foreman_attempt_completion {
        return foreman_decision_read(foreman_state);
    }
    match foreman_signal {
        ForemanAttemptSignal::ForemanAttemptEncoding(foreman_result) => {
            foreman_state.foreman_attempt_stage = Some(foreman_result.clone());
            foreman_stage_resolve(foreman_state, foreman_result)
        }
        ForemanAttemptSignal::ForemanAttemptPlacement(foreman_placement) => {
            let foreman_failure = match &foreman_placement {
                DockPlacement::DockPublication { .. } => None,
                DockPlacement::DockFailure {
                    dock_failure_reason,
                    dock_retained_path,
                    ..
                } => {
                    if let Some(foreman_retained_path) = dock_retained_path {
                        foreman_stage_retain(foreman_state, foreman_retained_path);
                    }
                    Some(dock_failure_reason.clone())
                }
            };
            foreman_state.foreman_attempt_placement = Some(foreman_placement);
            match foreman_failure {
                Some(foreman_reason) => foreman_fallback_start(foreman_state, foreman_reason),
                None => foreman_stage_resolve(foreman_state, JobStageResult::JobStageCompletion),
            }
        }
        ForemanAttemptSignal::ForemanAttemptSuccess => foreman_sequence_run(foreman_state),
        ForemanAttemptSignal::ForemanAttemptVerification(foreman_verification) => {
            let foreman_failure = match &foreman_verification {
                DockVerification::DockPresence(_) => None,
                DockVerification::DockAbsence(foreman_detail) => {
                    Some(String::from(*foreman_detail))
                }
                DockVerification::DockFailure(foreman_detail) => Some(foreman_detail.clone()),
            };
            foreman_state.foreman_attempt_verification = Some(foreman_verification);
            match foreman_failure {
                Some(foreman_reason) => foreman_fallback_start(foreman_state, foreman_reason),
                None => foreman_sequence_run(foreman_state),
            }
        }
        ForemanAttemptSignal::ForemanAttemptSalvage(foreman_answer) => {
            let foreman_result = match &foreman_answer {
                MenderSalvageAnswer::MenderSalvageCompletion(_) => {
                    JobStageResult::JobStageCompletion
                }
                MenderSalvageAnswer::MenderSalvageInterruption(_, foreman_result) => {
                    foreman_result.clone()
                }
            };
            foreman_state.foreman_attempt_salvage = Some(foreman_answer);
            foreman_stage_resolve(foreman_state, foreman_result)
        }
        ForemanAttemptSignal::ForemanAttemptCancellation => {
            foreman_fallback_start(foreman_state, String::from("attempt cancelled"))
        }
        ForemanAttemptSignal::ForemanSettlementFailure(foreman_reason) => {
            foreman_state.foreman_attempt_settlement = Some(foreman_reason);
            foreman_sequence_run(foreman_state)
        }
        ForemanAttemptSignal::ForemanAttemptRefusal(foreman_reason) => {
            foreman_fallback_start(foreman_state, foreman_reason)
        }
        ForemanAttemptSignal::ForemanAttemptRejection(foreman_reason) => {
            if foreman_state.foreman_attempt_fault.is_none() {
                foreman_state.foreman_attempt_rejection = Some(foreman_reason);
            }
            foreman_fallback_run(foreman_state)
        }
    }
}

fn foreman_stage_retain(foreman_state: &mut ForemanAttemptState, foreman_retained_path: &str) {
    if let Some(foreman_attempt) = &mut foreman_state.foreman_attempt_cleanup.wharf_cleanup_attempt
        && foreman_attempt.wharf_attempt_stage == foreman_retained_path
    {
        foreman_attempt.wharf_attempt_stage.clear();
    }
    foreman_state
        .foreman_attempt_cleanup
        .wharf_cleanup_stages
        .retain(|foreman_path| foreman_path != foreman_retained_path);
}

fn foreman_sequence_run(foreman_state: &mut ForemanAttemptState) -> ForemanAttemptDecision {
    let foreman_turns = if foreman_state.foreman_attempt_mode {
        FOREMAN_ATTEMPT_FALLBACK
    } else {
        FOREMAN_ATTEMPT_SEQUENCE
    };
    while let Some(foreman_unit) = foreman_turns
        .get(foreman_state.foreman_attempt_index)
        .copied()
    {
        foreman_state.foreman_attempt_index += 1;
        let foreman_skip = match foreman_unit {
            ForemanUnit::ForemanUnitSalvage => {
                foreman_state.foreman_attempt_cancellation
                    || foreman_state.foreman_attempt_blockage
                    || foreman_state.foreman_attempt_salvage.is_some()
            }
            ForemanUnit::ForemanUnitClearance => foreman_state.foreman_attempt_blockage,
            _ => false,
        };
        if foreman_skip {
            continue;
        }
        return ForemanAttemptDecision::ForemanAttemptTurn(foreman_unit);
    }
    foreman_state.foreman_attempt_completion = true;
    foreman_decision_read(foreman_state)
}

fn foreman_decision_read(foreman_state: &ForemanAttemptState) -> ForemanAttemptDecision {
    if let Some(foreman_reason) = &foreman_state.foreman_attempt_settlement {
        return ForemanAttemptDecision::ForemanSettlementFailure(foreman_reason.clone());
    }
    if foreman_state.foreman_attempt_blockage {
        return ForemanAttemptDecision::ForemanAttemptBlockage;
    }
    let foreman_flag = matches!(
        foreman_state.foreman_attempt_verification,
        Some(DockVerification::DockPresence(_))
    ) || matches!(
        &foreman_state.foreman_attempt_salvage,
        Some(
            MenderSalvageAnswer::MenderSalvageCompletion(foreman_outputs)
                | MenderSalvageAnswer::MenderSalvageInterruption(foreman_outputs, _)
        ) if !foreman_outputs.is_empty()
    );
    if (foreman_state.foreman_attempt_fault.is_some() || foreman_state.foreman_attempt_cancellation)
        && foreman_flag
    {
        return ForemanAttemptDecision::ForemanPartialResult;
    }
    if foreman_state.foreman_attempt_cancellation {
        return ForemanAttemptDecision::ForemanAttemptCancellation;
    }
    if foreman_state.foreman_attempt_rejection.is_some() {
        return ForemanAttemptDecision::ForemanAttemptRejection;
    }
    match &foreman_state.foreman_attempt_fault {
        Some(foreman_fault) => ForemanAttemptDecision::ForemanAttemptFailure(foreman_fault.clone()),
        None => ForemanAttemptDecision::ForemanAttemptCompletion,
    }
}

fn foreman_fallback_run(foreman_state: &mut ForemanAttemptState) -> ForemanAttemptDecision {
    if !foreman_state.foreman_attempt_mode {
        foreman_state.foreman_attempt_mode = true;
        foreman_state.foreman_attempt_index = 0;
    }
    foreman_sequence_run(foreman_state)
}

fn foreman_fallback_start(
    foreman_state: &mut ForemanAttemptState,
    foreman_reason: String,
) -> ForemanAttemptDecision {
    if foreman_state.foreman_attempt_fault.is_none() {
        foreman_state.foreman_attempt_fault = Some(foreman_reason);
    }
    foreman_fallback_run(foreman_state)
}

fn foreman_stage_resolve(
    foreman_state: &mut ForemanAttemptState,
    foreman_result: JobStageResult,
) -> ForemanAttemptDecision {
    let foreman_reason = match foreman_result {
        JobStageResult::JobStageBlockage {
            job_stage_reason,
            job_stage_cancellation,
        } => {
            foreman_state.foreman_attempt_blockage = true;
            foreman_state.foreman_attempt_cancellation |= job_stage_cancellation;
            job_stage_reason
        }
        JobStageResult::JobStageExit {
            job_stage_code,
            job_stage_reason,
            job_stage_cancellation,
        } => {
            if foreman_state.foreman_attempt_code.is_none() {
                foreman_state.foreman_attempt_code = job_stage_code;
            }
            foreman_state.foreman_attempt_cancellation |= job_stage_cancellation;
            job_stage_reason
        }
        JobStageResult::JobStageRefusal {
            job_stage_reason,
            job_stage_cancellation,
        } => {
            foreman_state.foreman_attempt_cancellation |= job_stage_cancellation;
            job_stage_reason
        }
        JobStageResult::JobStageFailure { job_stage_reason } => job_stage_reason,
        JobStageResult::JobStageCancellation
        | JobStageResult::JobStageResolution {
            job_stage_state: WharfState::WharfStateCancellation,
        } => {
            foreman_state.foreman_attempt_cancellation = true;
            String::from("attempt cancelled")
        }
        JobStageResult::JobStageResolution {
            job_stage_state: WharfState::WharfStateFailure | WharfState::WharfPartialState,
        } => String::from("attempt interrupted"),
        JobStageResult::JobStageResolution { .. } => {
            foreman_state.foreman_attempt_blockage = true;
            String::from("attempt unresolved")
        }
        JobStageResult::JobStageCompletion
            if !foreman_state.foreman_attempt_blockage
                && !foreman_state.foreman_attempt_cancellation =>
        {
            return foreman_sequence_run(foreman_state);
        }
        JobStageResult::JobStageCompletion => String::from("attempt stopped"),
    };
    if foreman_state.foreman_attempt_blockage {
        return foreman_fallback_start(foreman_state, foreman_reason);
    }
    if matches!(
        foreman_state.foreman_attempt_verification,
        Some(DockVerification::DockPresence(_))
    ) {
        if foreman_state.foreman_attempt_fault.is_none() {
            foreman_state.foreman_attempt_fault = Some(foreman_reason);
        }
        return foreman_sequence_run(foreman_state);
    }
    foreman_fallback_start(foreman_state, foreman_reason)
}

pub(super) fn foreman_retry_check(
    foreman_plan: &ForemanAttemptPlan,
    foreman_state: &ForemanAttemptState,
    foreman_decision: &ForemanAttemptDecision,
) -> bool {
    foreman_plan.foreman_retry_status
        && foreman_state.foreman_attempt_count < foreman_plan.foreman_attempt_limit
        && !foreman_state.foreman_attempt_cancellation
        && matches!(
            foreman_decision,
            ForemanAttemptDecision::ForemanAttemptFailure(_)
        )
}

pub(super) fn foreman_attempt_reset(foreman_state: &mut ForemanAttemptState) {
    let foreman_work = foreman_state.foreman_attempt_work;
    let foreman_count = foreman_state.foreman_attempt_count.saturating_add(1);
    *foreman_state = foreman_attempt_create(foreman_work);
    foreman_state.foreman_attempt_count = foreman_count;
}
