use alloc::vec::Vec;

use cadroue_application::depot::contract::DepotTransition;

use crate::foreman::contract::{
    ForemanAction, ForemanCause, ForemanCaution, ForemanFailure, ForemanFault, ForemanItemRemoval,
    ForemanPrompt, ForemanRefusal, ForemanVerdict,
};

use super::ForemanSession;
use super::action::{
    foreman_batch_prepare, foreman_cancel_prepare, foreman_delete_prepare, foreman_done_prepare,
    foreman_recall_prepare, foreman_remove_prepare, foreman_reset_prepare, foreman_result_apply,
    foreman_sharing_prepare,
};
use super::dispatch;
use super::session::{
    ForemanStationEntry, foreman_board_record, foreman_entry_clear, foreman_notice_send,
    foreman_snapshot_remove, foreman_station_find, foreman_station_select,
};
use super::view;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum ForemanBoardOrder {
    ForemanBoardHalt(u64),
    ForemanBoardAutomation(bool),
    ForemanBoardSharing(bool),
    ForemanBoardCancellation(u64, [u8; 16]),
    ForemanBoardDeletion,
    ForemanBoardClearance,
    ForemanBoardRemoval(Vec<[u8; 16]>),
    ForemanBoardRenewal(Vec<[u8; 16]>),
    ForemanBoardRecall(Vec<[u8; 16]>),
}

pub(super) enum ForemanUpdateMode {
    ForemanUpdateStation,
    ForemanUpdateBoard,
    ForemanUpdateSummary,
    ForemanUpdateRenewal,
}

pub(super) enum ForemanControlPlan {
    ForemanControlAbsence,
    ForemanControlPrompt(ForemanPrompt),
    ForemanControlRespite,
    ForemanControlOrders {
        foreman_orders_list: Vec<ForemanBoardOrder>,
        foreman_orders_mode: ForemanUpdateMode,
    },
}

pub(super) fn foreman_control_run(
    foreman: &mut ForemanSession,
    foreman_id: [u8; 16],
    foreman_action: ForemanAction,
) -> ForemanVerdict {
    foreman.foreman_option = super::foreman_option_load(foreman);
    let foreman_flag = matches!(foreman_action, ForemanAction::ForemanStartAction);
    let foreman_auto = matches!(
        foreman_action,
        ForemanAction::ForemanSetAction {
            foreman_action_flag: true
        }
    );
    let foreman_answer = if foreman_auto {
        super::foreman_snapshot_load(foreman)
            .map(|foreman_snapshot| view::foreman_claim_read(&foreman_snapshot))
    } else {
        Ok(false)
    };
    let (foreman_orders, foreman_mode) =
        match foreman_control_prepare(foreman, foreman_id, foreman_action, &foreman_answer) {
            Ok(foreman_plan) => foreman_plan,
            Err(foreman_verdict) => return foreman_verdict,
        };
    if foreman_flag {
        return super::foreman_dispatch_start(foreman, foreman_id);
    }
    let (mut foreman_failure, mut foreman_result) = (None, None);
    for foreman_board in foreman_orders {
        let foreman_removal = matches!(foreman_board, ForemanBoardOrder::ForemanBoardRemoval(_));
        let foreman_outcome = foreman_board_apply(foreman, foreman_board);
        foreman_result_apply(
            &mut foreman_failure,
            &mut foreman_result,
            foreman_removal,
            foreman_outcome,
        );
    }
    if matches!(foreman_mode, ForemanUpdateMode::ForemanUpdateRenewal) {
        super::foreman_summary_apply(foreman);
    } else {
        if !matches!(foreman_mode, ForemanUpdateMode::ForemanUpdateBoard) {
            super::foreman_summary_read(foreman);
        }
        let foreman_station =
            matches!(foreman_mode, ForemanUpdateMode::ForemanUpdateStation).then_some(foreman_id);
        foreman_board_record(foreman, foreman_station);
    }
    if foreman_auto && foreman_failure.is_none() {
        dispatch::foreman_auto_start(foreman);
    }
    foreman_result.unwrap_or_else(|| {
        foreman_failure.map_or(
            ForemanVerdict::ForemanAcceptance,
            ForemanVerdict::ForemanFailure,
        )
    })
}

fn foreman_board_apply(
    foreman: &mut ForemanSession,
    foreman_order: ForemanBoardOrder,
) -> Result<Vec<ForemanItemRemoval>, ForemanFailure> {
    match &foreman_order {
        ForemanBoardOrder::ForemanBoardDeletion => dispatch::foreman_removal_prepare(foreman),
        ForemanBoardOrder::ForemanBoardHalt(foreman_token)
        | ForemanBoardOrder::ForemanBoardCancellation(foreman_token, _)
            if dispatch::foreman_task_cancel(foreman, *foreman_token) =>
        {
            return Ok(Vec::new());
        }
        ForemanBoardOrder::ForemanBoardHalt(_) => {
            return Err(view::foreman_host_build(
                "control order dispatch is unavailable",
            ));
        }
        ForemanBoardOrder::ForemanBoardAutomation(_)
        | ForemanBoardOrder::ForemanBoardSharing(_) => {
            super::foreman_option_apply(foreman, &foreman_order)?;
            return Ok(Vec::new());
        }
        _ => {}
    }
    let foreman_snapshot = super::foreman_snapshot_load(foreman)?;
    let mut foreman_revision = foreman_snapshot.depot_revision;
    if let ForemanBoardOrder::ForemanBoardRemoval(foreman_list) = foreman_order {
        let foreman_choices = view::foreman_removal_select(&foreman_snapshot, &foreman_list);
        return Ok(foreman_choices
            .into_iter()
            .map(|foreman_choice| match foreman_choice {
                Err(foreman_status) => foreman_status,
                Ok(foreman_ticket) => view::foreman_removal_read(super::foreman_ticket_run(
                    foreman,
                    &mut foreman_revision,
                    foreman_ticket,
                    DepotTransition::DepotRemovalAction,
                )),
            })
            .collect());
    }
    let Some((foreman_tickets, foreman_transition)) =
        view::foreman_board_select(&foreman_snapshot, foreman_order)
    else {
        return Ok(Vec::new());
    };
    let mut foreman_error = None;
    for foreman_ticket in foreman_tickets {
        if let Err(foreman_failure) = super::foreman_ticket_run(
            foreman,
            &mut foreman_revision,
            foreman_ticket,
            foreman_transition.clone(),
        ) && foreman_error.is_none()
        {
            foreman_error = Some(view::foreman_refusal_read(foreman_failure));
        }
    }
    foreman_error.map_or(Ok(Vec::new()), Err)
}

fn foreman_control_prepare(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_action: ForemanAction,
    foreman_claim_answer: &Result<bool, ForemanFailure>,
) -> Result<(Vec<ForemanBoardOrder>, ForemanUpdateMode), ForemanVerdict> {
    let foreman_confirmation = foreman_session.foreman_option.preference_confirmation;
    let foreman_plan = match foreman_action {
        ForemanAction::ForemanStartAction => {
            foreman_start_prepare(foreman_session, foreman_station)
        }
        ForemanAction::ForemanPauseAction => {
            foreman_pause_prepare(foreman_session, foreman_station)
        }
        ForemanAction::ForemanStopAction => foreman_stop_prepare(foreman_session, foreman_station),
        ForemanAction::ForemanCancelAction {
            foreman_action_stamp,
        } => foreman_cancel_prepare(foreman_session, foreman_station, foreman_action_stamp),
        ForemanAction::ForemanDeleteAction {
            foreman_action_confirmation,
        } => Ok(foreman_delete_prepare(
            foreman_session,
            foreman_action_confirmation,
            foreman_confirmation,
        )),
        ForemanAction::ForemanSetAction {
            foreman_action_flag,
        } => foreman_auto_prepare(
            foreman_session,
            foreman_station,
            foreman_action_flag,
            foreman_claim_answer,
        ),
        ForemanAction::ForemanClearAction {
            foreman_action_confirmation,
        } => Ok(foreman_done_prepare(
            foreman_action_confirmation,
            foreman_confirmation,
        )),
        ForemanAction::ForemanRemoveAction {
            foreman_action_list,
        } => Ok(foreman_remove_prepare(foreman_action_list)),
        ForemanAction::ForemanBatchAction {
            foreman_action_list,
            foreman_action_confirmation,
        } => Ok(foreman_batch_prepare(
            foreman_action_list,
            foreman_action_confirmation,
            foreman_confirmation,
        )),
        ForemanAction::ForemanRetryAction {
            foreman_action_list,
        } => Ok(foreman_reset_prepare(foreman_action_list)),
        ForemanAction::ForemanRecallAction {
            foreman_action_backlog,
            foreman_action_running,
        } => Ok(foreman_recall_prepare(
            foreman_session,
            foreman_action_backlog,
            foreman_action_running,
        )),
        ForemanAction::ForemanSharingAction {
            foreman_action_flag,
        } => Ok(foreman_sharing_prepare(foreman_action_flag)),
    };
    let foreman_verdict = match foreman_plan {
        Err(foreman_error) => ForemanVerdict::ForemanFailure(foreman_error),
        Ok(ForemanControlPlan::ForemanControlAbsence) => ForemanVerdict::ForemanAcceptance,
        Ok(ForemanControlPlan::ForemanControlPrompt(foreman_prompt)) => {
            ForemanVerdict::ForemanConfirmation(foreman_prompt)
        }
        Ok(ForemanControlPlan::ForemanControlRespite) => {
            foreman_notice_send(foreman_session);
            ForemanVerdict::ForemanAcceptance
        }
        Ok(ForemanControlPlan::ForemanControlOrders {
            foreman_orders_list,
            foreman_orders_mode,
        }) => return Ok((foreman_orders_list, foreman_orders_mode)),
    };
    Err(foreman_verdict)
}

fn foreman_start_prepare(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
) -> Result<ForemanControlPlan, ForemanFailure> {
    let Some(foreman_entry) = foreman_station_select(foreman_session, foreman_station) else {
        return Err(ForemanFailure::ForemanFailureStation);
    };
    foreman_entry.foreman_entry_respite = false;
    foreman_entry.foreman_entry_caution = None;
    if foreman_entry.foreman_entry_token.is_some() {
        foreman_entry.foreman_entry_running = true;
        return Ok(ForemanControlPlan::ForemanControlRespite);
    }
    if foreman_entry.foreman_entry_running {
        return Ok(ForemanControlPlan::ForemanControlAbsence);
    }
    Ok(ForemanControlPlan::ForemanControlOrders {
        foreman_orders_list: Vec::new(),
        foreman_orders_mode: ForemanUpdateMode::ForemanUpdateStation,
    })
}

fn foreman_pause_prepare(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
) -> Result<ForemanControlPlan, ForemanFailure> {
    let Some(foreman_entry) = foreman_station_select(foreman_session, foreman_station) else {
        return Err(ForemanFailure::ForemanFailureStation);
    };
    foreman_entry.foreman_entry_caution = None;
    foreman_entry.foreman_entry_hold = None;
    let foreman_token = foreman_entry.foreman_entry_token;
    if foreman_token.is_none() && foreman_entry.foreman_entry_running {
        foreman_entry.foreman_entry_caution = Some(ForemanCaution::ForemanCautionRespite);
        return Ok(ForemanControlPlan::ForemanControlRespite);
    }
    foreman_entry.foreman_entry_respite = true;
    if foreman_token.is_some() {
        foreman_entry.foreman_entry_running = false;
    }
    Ok(ForemanControlPlan::ForemanControlRespite)
}

fn foreman_stop_prepare(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
) -> Result<ForemanControlPlan, ForemanFailure> {
    let Some(foreman_entry) = foreman_station_select(foreman_session, foreman_station) else {
        return Err(ForemanFailure::ForemanFailureStation);
    };
    let foreman_work = foreman_entry.foreman_entry_item.take();
    foreman_entry_clear(foreman_entry);
    let foreman_token = foreman_entry.foreman_entry_token.take();
    if let Some(foreman_work) = foreman_work {
        foreman_snapshot_remove(foreman_session, foreman_work);
    }
    for foreman_station_entry in &mut foreman_session.foreman_stations {
        foreman_station_entry.foreman_entry_auto = false;
    }
    let mut foreman_orders_list = Vec::new();
    if let Some(foreman_token) = foreman_token {
        foreman_orders_list.push(ForemanBoardOrder::ForemanBoardHalt(foreman_token));
    }
    foreman_orders_list.push(ForemanBoardOrder::ForemanBoardAutomation(false));
    Ok(ForemanControlPlan::ForemanControlOrders {
        foreman_orders_list,
        foreman_orders_mode: ForemanUpdateMode::ForemanUpdateBoard,
    })
}

fn foreman_auto_prepare(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_flag: bool,
    foreman_claim_answer: &Result<bool, ForemanFailure>,
) -> Result<ForemanControlPlan, ForemanFailure> {
    if foreman_station_find(foreman_session, foreman_station).is_none() {
        return Err(ForemanFailure::ForemanFailureStation);
    }
    if foreman_flag && let Err(foreman_error) = foreman_claim_answer {
        if let ForemanFailure::ForemanFailureRefusal(foreman_refusal) = foreman_error
            && let Some(foreman_entry) = foreman_station_select(foreman_session, foreman_station)
        {
            foreman_fault_set(foreman_entry, foreman_refusal);
        }
        return Err(foreman_error.clone());
    }
    for foreman_entry in &mut foreman_session.foreman_stations {
        foreman_entry.foreman_entry_auto = foreman_flag;
    }
    Ok(ForemanControlPlan::ForemanControlOrders {
        foreman_orders_list: alloc::vec![ForemanBoardOrder::ForemanBoardAutomation(foreman_flag)],
        foreman_orders_mode: ForemanUpdateMode::ForemanUpdateBoard,
    })
}

pub(super) fn foreman_wake_prepare(
    foreman_session: &mut ForemanSession,
    foreman_claim_answer: &Result<bool, ForemanFailure>,
) {
    if let Err(ForemanFailure::ForemanFailureRefusal(foreman_refusal)) = foreman_claim_answer {
        for foreman_entry in &mut foreman_session.foreman_stations {
            if foreman_entry.foreman_entry_auto
                && !foreman_entry.foreman_entry_running
                && !foreman_entry.foreman_entry_respite
            {
                foreman_fault_set(foreman_entry, foreman_refusal);
            }
        }
    }
}

fn foreman_fault_set(foreman_entry: &mut ForemanStationEntry, foreman_refusal: &ForemanRefusal) {
    if foreman_entry.foreman_entry_fault.is_none() {
        foreman_entry.foreman_entry_fault = Some(ForemanFault {
            foreman_fault_cause: ForemanCause::ForemanPreviewCause(foreman_refusal.clone()),
            foreman_fault_aftermath: None,
            foreman_fault_exit: None,
        });
    }
}
