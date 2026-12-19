use alloc::{string::String, vec::Vec};

use crate::foreman::contract::{
    ForemanFailure, ForemanItemRemoval, ForemanPrompt, ForemanRemovalTally, ForemanVerdict,
};

use super::ForemanSession;
use super::course::{ForemanBoardOrder, ForemanControlPlan, ForemanUpdateMode};
use super::session::{
    ForemanCancelHold, ForemanStationEntry, foreman_busy_check, foreman_drain_remove,
    foreman_snapshot_find, foreman_station_find, foreman_station_select, foreman_token_create,
};

pub(super) fn foreman_cancel_prepare(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_stamp: Option<u64>,
) -> Result<ForemanControlPlan, ForemanFailure> {
    if let Some(foreman_stamp) = foreman_stamp {
        let Some(foreman_entry) = foreman_station_select(foreman_session, foreman_station) else {
            return Err(ForemanFailure::ForemanFailureStation);
        };
        let Some(foreman_hold) = foreman_entry
            .foreman_entry_hold
            .take()
            .filter(|foreman_hold| foreman_hold.foreman_cancel_stamp == foreman_stamp)
        else {
            return Ok(ForemanControlPlan::ForemanControlAbsence);
        };
        let Some(foreman_token) = foreman_entry
            .foreman_entry_token
            .filter(|&foreman_key| Some(foreman_key) == foreman_hold.foreman_cancel_token)
        else {
            return Ok(ForemanControlPlan::ForemanControlAbsence);
        };
        let foreman_runner = foreman_entry.foreman_entry_runner;
        let foreman_work = foreman_entry.foreman_entry_item;
        let foreman_items: Vec<[u8; 16]> = foreman_hold
            .foreman_cancel_items
            .into_iter()
            .filter(|foreman_id| match foreman_work {
                Some(foreman_active_item) => foreman_active_item == *foreman_id,
                None => foreman_session
                    .foreman_summary
                    .foreman_summary_running
                    .iter()
                    .any(|foreman_row| {
                        foreman_row.foreman_row_runner == foreman_runner
                            && foreman_row.foreman_row_work == *foreman_id
                    }),
            })
            .collect();
        if foreman_items.is_empty() {
            return Ok(ForemanControlPlan::ForemanControlAbsence);
        }
        let foreman_entry = foreman_station_select(foreman_session, foreman_station)
            .ok_or(ForemanFailure::ForemanFailureStation)?;
        foreman_respite_clear(foreman_entry);
        let foreman_orders_list = foreman_items
            .into_iter()
            .map(|foreman_item| {
                ForemanBoardOrder::ForemanBoardCancellation(foreman_token, foreman_item)
            })
            .collect();
        return Ok(ForemanControlPlan::ForemanControlOrders {
            foreman_orders_list,
            foreman_orders_mode: ForemanUpdateMode::ForemanUpdateStation,
        });
    }
    let Some(foreman_entry) = foreman_station_find(foreman_session, foreman_station) else {
        return Err(ForemanFailure::ForemanFailureStation);
    };
    let mut foreman_rows: Vec<([u8; 16], String)> = foreman_session
        .foreman_summary
        .foreman_summary_running
        .iter()
        .filter(|foreman_row| foreman_row.foreman_row_runner == foreman_entry.foreman_entry_runner)
        .map(|foreman_row| {
            (
                foreman_row.foreman_row_work,
                foreman_row.foreman_row_output.clone(),
            )
        })
        .collect();
    if let Some(foreman_item) = foreman_entry.foreman_entry_item
        && !foreman_rows
            .iter()
            .any(|(foreman_work, _)| *foreman_work == foreman_item)
    {
        let foreman_name = foreman_snapshot_find(foreman_session, foreman_item)
            .map(|foreman_snapshot| foreman_snapshot.foreman_snapshot_output.clone())
            .unwrap_or_default();
        foreman_rows.push((foreman_item, foreman_name));
    }
    let Some(foreman_head) = foreman_rows.first() else {
        if let Some(foreman_entry) = foreman_station_select(foreman_session, foreman_station) {
            foreman_entry.foreman_entry_hold = None;
        }
        return Ok(ForemanControlPlan::ForemanControlAbsence);
    };
    let foreman_items: Vec<[u8; 16]> = foreman_rows
        .iter()
        .map(|(foreman_id, _)| *foreman_id)
        .collect();
    let foreman_prompt_name = (foreman_rows.len() == 1).then(|| foreman_head.1.clone());
    let foreman_prompt_count = foreman_rows.len();
    let foreman_prompt_stamp = foreman_token_create(foreman_session);
    let foreman_entry = foreman_station_select(foreman_session, foreman_station)
        .ok_or(ForemanFailure::ForemanFailureStation)?;
    let foreman_cancel_token = foreman_entry.foreman_entry_token;
    foreman_entry.foreman_entry_hold = Some(ForemanCancelHold {
        foreman_cancel_stamp: foreman_prompt_stamp,
        foreman_cancel_token,
        foreman_cancel_items: foreman_items,
    });
    Ok(ForemanControlPlan::ForemanControlPrompt(
        ForemanPrompt::ForemanCancelPrompt {
            foreman_prompt_name,
            foreman_prompt_count,
            foreman_prompt_stamp,
        },
    ))
}

pub(super) fn foreman_delete_prepare(
    foreman_session: &mut ForemanSession,
    foreman_confirmation: bool,
    foreman_option: bool,
) -> ForemanControlPlan {
    let foreman_activity = foreman_busy_check(foreman_session);
    if !foreman_confirmation && (foreman_activity || foreman_option) {
        return ForemanControlPlan::ForemanControlPrompt(ForemanPrompt::ForemanDeletePrompt {
            foreman_prompt_activity: foreman_activity,
        });
    }
    let mut foreman_orders_list: Vec<ForemanBoardOrder> = foreman_drain_remove(foreman_session)
        .into_iter()
        .map(ForemanBoardOrder::ForemanBoardHalt)
        .collect();
    foreman_orders_list.push(ForemanBoardOrder::ForemanBoardAutomation(false));
    foreman_orders_list.push(ForemanBoardOrder::ForemanBoardDeletion);
    ForemanControlPlan::ForemanControlOrders {
        foreman_orders_list,
        foreman_orders_mode: ForemanUpdateMode::ForemanUpdateSummary,
    }
}

pub(super) fn foreman_done_prepare(
    foreman_confirmation: bool,
    foreman_option: bool,
) -> ForemanControlPlan {
    if !foreman_confirmation && foreman_option {
        return ForemanControlPlan::ForemanControlPrompt(ForemanPrompt::ForemanClearancePrompt);
    }
    foreman_plan_build(
        ForemanBoardOrder::ForemanBoardClearance,
        ForemanUpdateMode::ForemanUpdateSummary,
    )
}

pub(super) fn foreman_remove_prepare(foreman_list: Vec<[u8; 16]>) -> ForemanControlPlan {
    if foreman_list.is_empty() {
        return ForemanControlPlan::ForemanControlAbsence;
    }
    foreman_plan_build(
        ForemanBoardOrder::ForemanBoardRemoval(foreman_list),
        ForemanUpdateMode::ForemanUpdateSummary,
    )
}

pub(super) fn foreman_batch_prepare(
    foreman_list: Vec<[u8; 16]>,
    foreman_confirmation: bool,
    foreman_option: bool,
) -> ForemanControlPlan {
    if foreman_list.is_empty() {
        return ForemanControlPlan::ForemanControlAbsence;
    }
    if !foreman_confirmation && foreman_option {
        return ForemanControlPlan::ForemanControlPrompt(ForemanPrompt::ForemanBatchPrompt {
            foreman_prompt_count: foreman_list.len(),
        });
    }
    foreman_remove_prepare(foreman_list)
}

pub(super) fn foreman_reset_prepare(foreman_list: Vec<[u8; 16]>) -> ForemanControlPlan {
    if foreman_list.is_empty() {
        return ForemanControlPlan::ForemanControlAbsence;
    }
    foreman_plan_build(
        ForemanBoardOrder::ForemanBoardRenewal(foreman_list),
        ForemanUpdateMode::ForemanUpdateRenewal,
    )
}

pub(super) fn foreman_recall_prepare(
    foreman_session: &mut ForemanSession,
    foreman_backlog: Vec<[u8; 16]>,
    foreman_running: Vec<[u8; 16]>,
) -> ForemanControlPlan {
    if foreman_backlog.is_empty() && foreman_running.is_empty() {
        return ForemanControlPlan::ForemanControlAbsence;
    }
    let mut foreman_orders_list = Vec::new();
    if !foreman_backlog.is_empty() {
        foreman_orders_list.push(ForemanBoardOrder::ForemanBoardRecall(foreman_backlog));
    }
    for foreman_item in foreman_running {
        let foreman_runner = foreman_session
            .foreman_summary
            .foreman_summary_running
            .iter()
            .find(|foreman_row| foreman_row.foreman_row_work == foreman_item)
            .map(|foreman_row| foreman_row.foreman_row_runner);
        for foreman_entry in &mut foreman_session.foreman_stations {
            let foreman_flag = foreman_entry.foreman_entry_item == Some(foreman_item)
                || foreman_runner
                    .is_some_and(|foreman_id| foreman_entry.foreman_entry_runner == foreman_id);
            if !foreman_flag {
                continue;
            }
            if let Some(foreman_token) = foreman_entry.foreman_entry_token {
                foreman_respite_clear(foreman_entry);
                foreman_orders_list.push(ForemanBoardOrder::ForemanBoardCancellation(
                    foreman_token,
                    foreman_item,
                ));
            }
        }
    }
    ForemanControlPlan::ForemanControlOrders {
        foreman_orders_list,
        foreman_orders_mode: ForemanUpdateMode::ForemanUpdateSummary,
    }
}

pub(super) fn foreman_sharing_prepare(foreman_flag: bool) -> ForemanControlPlan {
    foreman_plan_build(
        ForemanBoardOrder::ForemanBoardSharing(foreman_flag),
        ForemanUpdateMode::ForemanUpdateRenewal,
    )
}

fn foreman_plan_build(
    foreman_order: ForemanBoardOrder,
    foreman_orders_mode: ForemanUpdateMode,
) -> ForemanControlPlan {
    ForemanControlPlan::ForemanControlOrders {
        foreman_orders_list: alloc::vec![foreman_order],
        foreman_orders_mode,
    }
}

fn foreman_respite_clear(foreman_entry: &mut ForemanStationEntry) {
    if foreman_entry.foreman_entry_respite {
        foreman_entry.foreman_entry_respite = false;
        foreman_entry.foreman_entry_running = true;
    }
}

fn foreman_removal_build(
    foreman_outcome: Result<Vec<ForemanItemRemoval>, ForemanFailure>,
) -> ForemanVerdict {
    match foreman_outcome {
        Ok(foreman_rows) => {
            let mut foreman_tally = ForemanRemovalTally {
                foreman_removal_total: foreman_rows.len(),
                ..ForemanRemovalTally::default()
            };
            for foreman_item in &foreman_rows {
                match foreman_item {
                    ForemanItemRemoval::ForemanItemDeletion => {
                        foreman_tally.foreman_removal_deletion += 1
                    }
                    ForemanItemRemoval::ForemanItemHold => foreman_tally.foreman_removal_hold += 1,
                    ForemanItemRemoval::ForemanItemBlockage => {
                        foreman_tally.foreman_removal_blockage += 1
                    }
                    ForemanItemRemoval::ForemanItemAbsence => {}
                }
            }
            if foreman_tally.foreman_removal_hold > 0 || foreman_tally.foreman_removal_blockage > 0
            {
                ForemanVerdict::ForemanAdvisory(foreman_tally)
            } else {
                ForemanVerdict::ForemanAcceptance
            }
        }
        Err(foreman_error) => ForemanVerdict::ForemanFailure(foreman_error),
    }
}

pub(super) fn foreman_result_apply(
    foreman_failure: &mut Option<ForemanFailure>,
    foreman_result: &mut Option<ForemanVerdict>,
    foreman_flag: bool,
    foreman_outcome: Result<Vec<ForemanItemRemoval>, ForemanFailure>,
) {
    if foreman_flag {
        *foreman_result = Some(foreman_removal_build(foreman_outcome));
    } else if let Err(foreman_error) = foreman_outcome
        && foreman_failure.is_none()
    {
        *foreman_failure = Some(foreman_error);
    }
}
