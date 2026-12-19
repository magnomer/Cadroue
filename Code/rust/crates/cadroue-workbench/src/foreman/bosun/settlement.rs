use alloc::string::String;

use cadroue_application::depot::contract::{
    DepotFailure, DepotOutcome, DepotProgress, DepotSettlement, DepotTicket, DepotTransition,
};
use cadroue_application::dock::contract::{DockPlacement, DockVerification};
use cadroue_application::mender::contract::MenderSalvageAnswer;
use cadroue_application::wharf::contract::{WharfPreparation, WharfRefusal, WharfStage};

use crate::foreman::contract::{
    ForemanAttemptDecision, ForemanAttemptPlan, ForemanAttemptSignal, ForemanAttemptState,
    ForemanAttemptSummary,
};

pub(super) fn bosun_preparation_resolve(
    bosun_target: &mut Option<WharfPreparation>,
    bosun_result: Result<WharfPreparation, WharfRefusal>,
) -> ForemanAttemptSignal {
    match bosun_result {
        Ok(bosun_item) => {
            *bosun_target = Some(bosun_item);
            ForemanAttemptSignal::ForemanAttemptSuccess
        }
        Err(WharfRefusal::WharfRefusalCancellation) => {
            ForemanAttemptSignal::ForemanAttemptCancellation
        }
        Err(WharfRefusal::WharfRefusalFailure(bosun_reason)) => {
            ForemanAttemptSignal::ForemanAttemptRejection(bosun_reason)
        }
    }
}

pub(super) fn bosun_failure_format(bosun_failure: DepotFailure) -> String {
    String::from(match bosun_failure {
        DepotFailure::DepotConflict => "depot conflict",
        DepotFailure::DepotCorruption => "depot corruption",
        DepotFailure::DepotUnavailability => "depot unavailable",
        DepotFailure::DepotUncertainty => "depot uncertain",
        DepotFailure::DepotExhaustion => "depot exhausted",
        DepotFailure::DepotRefusal => "depot refused",
    })
}

pub(super) fn bosun_transition_build(bosun_state: &ForemanAttemptState) -> DepotTransition {
    let bosun_bytes = match &bosun_state.foreman_attempt_verification {
        Some(DockVerification::DockPresence(bosun_size)) => Some(*bosun_size),
        _ => None,
    };
    let bosun_has_salvage = matches!(
        &bosun_state.foreman_attempt_salvage,
        Some(
            MenderSalvageAnswer::MenderSalvageCompletion(bosun_outputs)
                | MenderSalvageAnswer::MenderSalvageInterruption(bosun_outputs, _)
        ) if !bosun_outputs.is_empty()
    );
    let bosun_has_output = bosun_bytes.is_some() || bosun_has_salvage;
    let bosun_interruption =
        bosun_state.foreman_attempt_fault.is_some() || bosun_state.foreman_attempt_cancellation;
    if !bosun_state.foreman_attempt_blockage
        && bosun_state.foreman_attempt_cancellation
        && !bosun_has_output
    {
        return DepotTransition::DepotCancellationAction;
    }
    let (bosun_outcome, bosun_fraction) = if bosun_state.foreman_attempt_blockage {
        (DepotOutcome::DepotBlockageResult, 0.0)
    } else if bosun_interruption {
        if bosun_has_output {
            (DepotOutcome::DepotPartialResult, 0.0)
        } else {
            (DepotOutcome::DepotFailureResult, 0.0)
        }
    } else if bosun_bytes.is_some() {
        (DepotOutcome::DepotCompletionResult, 1.0)
    } else {
        (DepotOutcome::DepotFailureResult, 0.0)
    };
    let depot_publication = match (&bosun_state.foreman_attempt_placement, bosun_bytes) {
        (
            Some(DockPlacement::DockPublication {
                dock_output_path,
                dock_output_name,
            }),
            Some(_),
        ) => Some((dock_output_path.clone(), dock_output_name.clone())),
        _ => None,
    };
    DepotTransition::DepotSettlementAction(DepotSettlement {
        depot_outcome: bosun_outcome,
        depot_progress: DepotProgress {
            depot_stage: WharfStage::WharfStageAbsence,
            depot_fraction: bosun_fraction,
            depot_message: bosun_state
                .foreman_attempt_fault
                .clone()
                .unwrap_or_default(),
        },
        depot_bytes: bosun_bytes,
        depot_media: None,
        depot_code: bosun_state.foreman_attempt_code,
        depot_publication,
    })
}

pub(super) fn bosun_summary_build(
    bosun_plan: &ForemanAttemptPlan,
    bosun_decision: ForemanAttemptDecision,
    bosun_state: &ForemanAttemptState,
    bosun_ticket: DepotTicket,
    bosun_output: String,
) -> ForemanAttemptSummary {
    let foreman_summary_suspension = bosun_plan.foreman_attempt_suspension
        && matches!(
            bosun_decision,
            ForemanAttemptDecision::ForemanSettlementFailure(_)
                | ForemanAttemptDecision::ForemanAttemptBlockage
                | ForemanAttemptDecision::ForemanAttemptFailure(_)
                | ForemanAttemptDecision::ForemanAttemptRejection
                | ForemanAttemptDecision::ForemanAttemptTurn(_)
        );
    ForemanAttemptSummary {
        foreman_summary_decision: bosun_decision,
        foreman_summary_suspension,
        foreman_summary_fault: bosun_state
            .foreman_attempt_fault
            .clone()
            .or_else(|| bosun_state.foreman_attempt_rejection.clone()),
        foreman_summary_code: bosun_state.foreman_attempt_code,
        foreman_summary_output: bosun_output,
        foreman_summary_leftover: bosun_state.foreman_attempt_leftover.clone(),
        foreman_summary_ticket: bosun_ticket,
    }
}
