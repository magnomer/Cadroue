pub(in crate::foreman) mod contract;
mod settlement;

use alloc::string::String;

use cadroue_application::depot::contract::{
    DepotFailure, DepotProgress, DepotStoredFact, DepotTicket, DepotTransition,
};
use cadroue_application::dock::contract::DockPlacement;
use cadroue_application::wharf::contract::{WharfAllocation, WharfPreparation, WharfStage};

use crate::foreman::contract::{
    ForemanAttemptDecision, ForemanAttemptOrder, ForemanAttemptPlan, ForemanAttemptSignal,
    ForemanAttemptState, ForemanAttemptSummary, ForemanSession, ForemanUnit,
};

use self::contract::{BosunContract, BosunPort};
use self::settlement::{
    bosun_failure_format, bosun_preparation_resolve, bosun_summary_build, bosun_transition_build,
};

const BOSUN_RECONCILE_LIMIT: usize = 3;

pub(in crate::foreman) struct BosunEntrance;

struct BosunContext<'attempt, Relay> {
    bosun_port: &'attempt Relay,
    bosun_session: &'attempt ForemanSession,
    bosun_order: &'attempt ForemanAttemptOrder,
    bosun_ticket: DepotTicket,
    bosun_claim_flag: bool,
    bosun_seconds: Option<f64>,
    bosun_preparation: Option<WharfPreparation>,
    bosun_allocation: Option<WharfAllocation>,
    bosun_cancellation: &'attempt (dyn Fn() -> bool + Send + Sync),
    bosun_progress: &'attempt mut dyn FnMut(WharfStage, &str, Option<f64>),
}

impl BosunContract for BosunEntrance {
    fn bosun_attempt_run<Relay: BosunPort>(
        &self,
        bosun_port: &Relay,
        bosun_session: &ForemanSession,
        bosun_plan: &ForemanAttemptPlan,
        bosun_state: &mut ForemanAttemptState,
        bosun_order: &ForemanAttemptOrder,
        bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
        bosun_progress: &mut dyn FnMut(WharfStage, &str, Option<f64>),
    ) -> ForemanAttemptSummary {
        let mut bosun_context = BosunContext {
            bosun_port,
            bosun_session,
            bosun_order,
            bosun_ticket: bosun_order.foreman_order_ticket,
            bosun_claim_flag: matches!(
                bosun_order.foreman_order_ticket.depot_owner,
                DepotStoredFact::DepotValue(_)
            ),
            bosun_seconds: None,
            bosun_preparation: None,
            bosun_allocation: None,
            bosun_cancellation,
            bosun_progress,
        };
        let mut bosun_decision = bosun_port
            .bosun_attempt_apply(bosun_state, ForemanAttemptSignal::ForemanAttemptSuccess);
        while let ForemanAttemptDecision::ForemanAttemptTurn(bosun_unit) = bosun_decision {
            let bosun_signal = bosun_turn_run(&mut bosun_context, bosun_unit, bosun_state);
            bosun_decision = bosun_port.bosun_attempt_apply(bosun_state, bosun_signal);
        }
        bosun_summary_build(
            bosun_plan,
            bosun_decision,
            bosun_state,
            bosun_context.bosun_ticket,
            bosun_context.bosun_allocation.map_or_else(
                || bosun_order.foreman_order_item.wharf_output_path.clone(),
                |bosun_allocation| bosun_allocation.wharf_allocation_output,
            ),
        )
    }
}

fn bosun_turn_run<Relay: BosunPort>(
    bosun_context: &mut BosunContext<'_, Relay>,
    bosun_unit: ForemanUnit,
    bosun_state: &mut ForemanAttemptState,
) -> ForemanAttemptSignal {
    use DepotTransition::{DepotClaimAction, DepotRenewalAction};
    use ForemanAttemptSignal::*;
    use ForemanUnit::*;
    let bosun_port = bosun_context.bosun_port;
    let bosun_session = bosun_context.bosun_session;
    let bosun_order = bosun_context.bosun_order;
    let bosun_cleanup = &mut bosun_state.foreman_attempt_cleanup;
    match bosun_unit {
        ForemanUnitPreparation => bosun_preparation_resolve(
            &mut bosun_context.bosun_preparation,
            bosun_port.bosun_preparation_read(
                bosun_session,
                bosun_order,
                bosun_context.bosun_cancellation,
            ),
        ),
        ForemanUnitOpening => {
            if (bosun_context.bosun_cancellation)() {
                return ForemanAttemptCancellation;
            }
            let depot_measurement =
                bosun_context
                    .bosun_preparation
                    .as_mut()
                    .and_then(|bosun_preparation| {
                        bosun_preparation.wharf_preparation_measurement.take()
                    });
            bosun_context.bosun_seconds = depot_measurement
                .as_ref()
                .and_then(|bosun_measurement| bosun_measurement.wharf_merge_seconds);
            let bosun_result = bosun_ticket_commit(
                bosun_context,
                DepotClaimAction {
                    depot_runner: bosun_order.foreman_order_runner,
                    depot_measurement,
                },
            );
            match bosun_result {
                Ok(()) => {
                    bosun_context.bosun_claim_flag = true;
                    ForemanAttemptSuccess
                }
                Err(bosun_error) => ForemanAttemptRefusal(bosun_failure_format(bosun_error)),
            }
        }
        ForemanUnitAllocation => match bosun_context.bosun_preparation.take() {
            Some(bosun_item) => match bosun_port.bosun_allocation_read(bosun_session, bosun_item) {
                Ok((bosun_allocation, bosun_ready_cleanup)) => {
                    *bosun_cleanup = bosun_ready_cleanup;
                    bosun_context.bosun_allocation = Some(bosun_allocation);
                    ForemanAttemptSuccess
                }
                Err(bosun_reason) => ForemanAttemptRefusal(bosun_reason),
            },
            None => ForemanAttemptRefusal(String::from("missing preparation")),
        },
        ForemanUnitRegistration => {
            let Some(bosun_item) = &bosun_context.bosun_allocation else {
                return ForemanAttemptRefusal(String::from("missing allocation"));
            };
            match bosun_ticket_commit(
                bosun_context,
                DepotRenewalAction(bosun_item.wharf_allocation_output.clone()),
            ) {
                Ok(()) => ForemanAttemptSuccess,
                Err(bosun_error) => ForemanAttemptRefusal(bosun_failure_format(bosun_error)),
            }
        }
        ForemanUnitEncoding => match bosun_context.bosun_allocation.as_ref() {
            Some(bosun_item) if bosun_order.foreman_order_repair => {
                ForemanAttemptEncoding(bosun_port.bosun_repair_run(
                    bosun_session,
                    bosun_order,
                    bosun_item,
                    bosun_cleanup,
                    bosun_context.bosun_cancellation,
                ))
            }
            Some(bosun_item) => ForemanAttemptEncoding(bosun_port.bosun_encoding_run(
                bosun_session,
                bosun_order,
                bosun_item,
                bosun_cleanup,
                bosun_context.bosun_cancellation,
                &mut |bosun_stage, bosun_label| {
                    (bosun_context.bosun_progress)(
                        bosun_stage,
                        bosun_label,
                        bosun_context.bosun_seconds,
                    )
                },
            )),
            None => ForemanAttemptRefusal(String::from("missing allocation")),
        },
        ForemanUnitPlacement => match bosun_context.bosun_allocation.as_ref() {
            Some(bosun_item) => ForemanAttemptPlacement(bosun_port.bosun_output_publish(
                bosun_session,
                bosun_item,
                bosun_cleanup,
            )),
            None => ForemanAttemptRefusal(String::from("missing allocation")),
        },
        ForemanUnitVerification => match &bosun_state.foreman_attempt_placement {
            Some(DockPlacement::DockPublication {
                dock_output_path, ..
            }) => ForemanAttemptVerification(
                bosun_port.bosun_output_read(bosun_session, dock_output_path),
            ),
            _ => ForemanAttemptSuccess,
        },
        ForemanUnitSalvage => match (
            bosun_context.bosun_allocation.as_ref(),
            bosun_state.foreman_attempt_stage.as_ref(),
        ) {
            (Some(bosun_item), Some(bosun_stage)) if bosun_order.foreman_order_repair => {
                ForemanAttemptSalvage(bosun_port.bosun_salvage_run(
                    bosun_session,
                    bosun_order,
                    bosun_item,
                    bosun_stage,
                    bosun_context.bosun_cancellation,
                ))
            }
            _ => ForemanAttemptSuccess,
        },
        ForemanUnitSettlement | ForemanUnitFailure => bosun_settle_run(bosun_context, bosun_state),
        ForemanUnitClearance => {
            bosun_state
                .foreman_attempt_leftover
                .extend(bosun_port.bosun_attempt_clear(bosun_session, bosun_cleanup));
            ForemanAttemptSuccess
        }
    }
}

fn bosun_settle_run<Relay: BosunPort>(
    bosun_context: &mut BosunContext<'_, Relay>,
    bosun_state: &mut ForemanAttemptState,
) -> ForemanAttemptSignal {
    let bosun_transition = if !bosun_context.bosun_claim_flag {
        if bosun_state.foreman_attempt_cancellation || (bosun_context.bosun_cancellation)() {
            bosun_state.foreman_attempt_cancellation = true;
            DepotTransition::DepotCancellationAction
        } else if let Some(bosun_reason) = &bosun_state.foreman_attempt_rejection {
            DepotTransition::DepotRejectionAction(DepotProgress {
                depot_stage: WharfStage::WharfStageAbsence,
                depot_fraction: 0.0,
                depot_message: bosun_reason.clone(),
            })
        } else {
            return ForemanAttemptSignal::ForemanAttemptSuccess;
        }
    } else {
        bosun_transition_build(bosun_state)
    };
    match bosun_ticket_commit(bosun_context, bosun_transition) {
        Ok(()) => ForemanAttemptSignal::ForemanAttemptSuccess,
        Err(bosun_error) => {
            ForemanAttemptSignal::ForemanSettlementFailure(bosun_failure_format(bosun_error))
        }
    }
}

fn bosun_ticket_commit<Relay: BosunPort>(
    bosun_context: &mut BosunContext<'_, Relay>,
    bosun_transition: DepotTransition,
) -> Result<(), DepotFailure> {
    let bosun_port = bosun_context.bosun_port;
    let bosun_session = bosun_context.bosun_session;
    for _ in 0..BOSUN_RECONCILE_LIMIT {
        match bosun_port.bosun_ticket_apply(
            bosun_session,
            bosun_context.bosun_ticket,
            bosun_transition.clone(),
        ) {
            Ok(bosun_receipt) => {
                if let Some(bosun_item) = &mut bosun_context.bosun_preparation {
                    bosun_item.wharf_preparation_registry = bosun_receipt.depot_exclusions;
                }
                bosun_context.bosun_ticket = bosun_receipt.depot_ticket;
                return Ok(());
            }
            Err(DepotFailure::DepotConflict) => {
                let bosun_snapshot = bosun_port.bosun_snapshot_read(bosun_session)?;
                let bosun_ticket = bosun_context.bosun_ticket;
                let bosun_presence = bosun_snapshot.depot_list.iter().any(|bosun_entry| {
                    bosun_entry.depot_item.wharf_identity == bosun_ticket.depot_work
                        && bosun_entry.depot_partition == bosun_ticket.depot_partition
                        && bosun_entry.depot_admission == bosun_ticket.depot_admission
                        && bosun_entry.depot_generation == bosun_ticket.depot_generation
                        && bosun_entry.depot_owner == bosun_ticket.depot_owner
                });
                if !bosun_presence || bosun_snapshot.depot_revision == bosun_ticket.depot_revision {
                    return Err(DepotFailure::DepotConflict);
                }
                bosun_context.bosun_ticket.depot_revision = bosun_snapshot.depot_revision;
            }
            Err(bosun_error) => return Err(bosun_error),
        }
    }
    Err(DepotFailure::DepotConflict)
}
