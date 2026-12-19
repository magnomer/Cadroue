use alloc::{collections::BTreeSet, vec, vec::Vec};

use super::HeadcountSession;
use super::snapshot::{headcount_cancel_check, headcount_lines_read, headcount_restart_check};
use crate::headcount::contract::{HeadcountCondition, HeadcountKeeper, HeadcountOffer};

#[derive(Clone, Copy)]
pub(super) enum HeadcountTarget {
    HeadcountTargetLine([u8; 16]),
    HeadcountTargetBatch([u8; 16]),
    HeadcountTargetAbsence,
}

#[derive(Clone, Copy)]
enum HeadcountMatchKind {
    HeadcountMatchRenewal,
    HeadcountMatchCancellation,
    HeadcountMatchCompletion,
}

fn headcount_presence_check(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> bool {
    headcount_session
        .headcount_reading
        .headcount_reading_order
        .contains(&headcount_identity)
}

fn headcount_sheet_check(headcount_session: &HeadcountSession, headcount_batch: [u8; 16]) -> bool {
    headcount_session
        .headcount_reading
        .headcount_reading_sheets
        .iter()
        .any(|headcount_sheet| headcount_sheet.headcount_batch == headcount_batch)
}

fn headcount_current_read(headcount_session: &HeadcountSession) -> Option<[u8; 16]> {
    headcount_session
        .headcount_current
        .filter(|headcount_identity| {
            headcount_session
                .headcount_chosen
                .contains(headcount_identity)
                && headcount_presence_check(headcount_session, *headcount_identity)
        })
}

pub(super) fn headcount_line_check(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> bool {
    headcount_session
        .headcount_chosen
        .contains(&headcount_identity)
        && headcount_presence_check(headcount_session, headcount_identity)
}

pub(super) fn headcount_batch_check(
    headcount_session: &HeadcountSession,
    headcount_batch: [u8; 16],
) -> bool {
    headcount_session.headcount_batch == Some(headcount_batch)
        && headcount_sheet_check(headcount_session, headcount_batch)
}

fn headcount_current_sync(headcount_session: &mut HeadcountSession) {
    headcount_session.headcount_current = headcount_session
        .headcount_reading
        .headcount_reading_order
        .iter()
        .copied()
        .find(|headcount_item| headcount_session.headcount_chosen.contains(headcount_item));
}

fn headcount_range_apply(
    headcount_session: &mut HeadcountSession,
    headcount_order: &[[u8; 16]],
    headcount_identity: [u8; 16],
    headcount_inversion: bool,
) {
    let headcount_anchor = headcount_current_read(headcount_session);
    let headcount_scope: Vec<[u8; 16]> = headcount_order
        .iter()
        .copied()
        .filter(|headcount_item| {
            headcount_session
                .headcount_reading
                .headcount_reading_order
                .contains(headcount_item)
        })
        .collect();
    let headcount_span = headcount_anchor.and_then(|headcount_origin| {
        let headcount_anchor_position = headcount_scope
            .iter()
            .position(|headcount_item| *headcount_item == headcount_origin)?;
        let headcount_target_position = headcount_scope
            .iter()
            .position(|headcount_item| *headcount_item == headcount_identity)?;
        let (headcount_bottom, headcount_ceiling) =
            if headcount_anchor_position <= headcount_target_position {
                (headcount_anchor_position, headcount_target_position)
            } else {
                (headcount_target_position, headcount_anchor_position)
            };
        headcount_scope.get(headcount_bottom..=headcount_ceiling)
    });
    match (headcount_span, headcount_inversion) {
        (Some(headcount_span), true) => {
            headcount_session
                .headcount_chosen
                .extend(headcount_span.iter().copied());
        }
        (Some(headcount_span), false) => {
            headcount_session.headcount_chosen = headcount_span.iter().copied().collect();
        }
        (None, true) => {
            headcount_session
                .headcount_chosen
                .insert(headcount_identity);
            headcount_session.headcount_current = Some(headcount_identity);
        }
        (None, false) => {
            headcount_session.headcount_chosen = BTreeSet::from([headcount_identity]);
            headcount_session.headcount_current = Some(headcount_identity);
        }
    }
}

pub(super) fn headcount_select(
    headcount_session: &mut HeadcountSession,
    headcount_identity: [u8; 16],
    headcount_range: bool,
    headcount_inversion: bool,
    headcount_order: &[[u8; 16]],
) -> bool {
    headcount_session
        .headcount_chosen
        .retain(|headcount_chosen| {
            headcount_session
                .headcount_reading
                .headcount_reading_order
                .contains(headcount_chosen)
        });
    if !headcount_presence_check(headcount_session, headcount_identity) {
        return false;
    }
    headcount_session.headcount_batch = None;
    if headcount_range {
        headcount_range_apply(
            headcount_session,
            headcount_order,
            headcount_identity,
            headcount_inversion,
        );
        return true;
    }
    if headcount_inversion {
        if headcount_session
            .headcount_chosen
            .remove(&headcount_identity)
        {
            if headcount_session.headcount_current == Some(headcount_identity) {
                headcount_current_sync(headcount_session);
            }
        } else {
            headcount_session
                .headcount_chosen
                .insert(headcount_identity);
            headcount_session.headcount_current = Some(headcount_identity);
        }
    } else {
        headcount_session.headcount_chosen = BTreeSet::from([headcount_identity]);
        headcount_session.headcount_current = Some(headcount_identity);
    }
    true
}

pub(super) fn headcount_batch_select(
    headcount_session: &mut HeadcountSession,
    headcount_batch: [u8; 16],
) -> bool {
    if !headcount_sheet_check(headcount_session, headcount_batch) {
        return false;
    }
    headcount_session.headcount_batch = Some(headcount_batch);
    headcount_session.headcount_chosen.clear();
    headcount_session.headcount_current = None;
    true
}

pub(super) fn headcount_selection_remove(
    headcount_session: &mut HeadcountSession,
    headcount_list: &[[u8; 16]],
) {
    for headcount_item in headcount_list {
        headcount_session.headcount_chosen.remove(headcount_item);
        if headcount_session.headcount_current == Some(*headcount_item) {
            headcount_session.headcount_current = None;
        }
    }
    if headcount_session.headcount_current.is_none() {
        headcount_current_sync(headcount_session);
    }
}

pub(super) fn headcount_selection_clear(headcount_session: &mut HeadcountSession) {
    headcount_session.headcount_chosen.clear();
    headcount_session.headcount_current = None;
    headcount_session.headcount_batch = None;
}

pub(super) fn headcount_target_read(headcount_session: &HeadcountSession) -> HeadcountTarget {
    let headcount_batch = headcount_session
        .headcount_batch
        .filter(|headcount_batch| headcount_sheet_check(headcount_session, *headcount_batch));
    if let Some(headcount_batch) = headcount_batch {
        return HeadcountTarget::HeadcountTargetBatch(headcount_batch);
    }
    match headcount_current_read(headcount_session) {
        Some(headcount_identity) => HeadcountTarget::HeadcountTargetLine(headcount_identity),
        None => HeadcountTarget::HeadcountTargetAbsence,
    }
}

fn headcount_state_find(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> Option<(HeadcountCondition, HeadcountKeeper)> {
    headcount_lines_read(&headcount_session.headcount_reading, None)
        .find(|headcount_line| headcount_line.headcount_identity == headcount_identity)
        .map(|headcount_line| {
            (
                headcount_line.headcount_condition,
                headcount_line.headcount_keeper,
            )
        })
}

fn headcount_list_read(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> Vec<[u8; 16]> {
    if headcount_line_check(headcount_session, headcount_identity) {
        headcount_session
            .headcount_reading
            .headcount_reading_order
            .iter()
            .copied()
            .filter(|headcount_item| headcount_session.headcount_chosen.contains(headcount_item))
            .collect()
    } else if headcount_presence_check(headcount_session, headcount_identity) {
        vec![headcount_identity]
    } else {
        Vec::new()
    }
}

pub(super) fn headcount_selection_read(headcount_session: &HeadcountSession) -> Vec<[u8; 16]> {
    headcount_session
        .headcount_reading
        .headcount_reading_order
        .iter()
        .copied()
        .filter(|headcount_item| {
            headcount_session.headcount_chosen.contains(headcount_item)
                && headcount_state_find(headcount_session, *headcount_item).is_some_and(
                    |(headcount_condition, _)| {
                        headcount_condition != HeadcountCondition::HeadcountConditionRunning
                    },
                )
        })
        .collect()
}

pub(super) fn headcount_batch_read(
    headcount_session: &HeadcountSession,
    headcount_batch: [u8; 16],
) -> Vec<[u8; 16]> {
    headcount_lines_read(&headcount_session.headcount_reading, Some(headcount_batch))
        .map(|headcount_line| headcount_line.headcount_identity)
        .collect()
}

fn headcount_matching_read(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
    headcount_match_kind: HeadcountMatchKind,
) -> Vec<[u8; 16]> {
    headcount_list_read(headcount_session, headcount_identity)
        .into_iter()
        .filter(|headcount_item| {
            headcount_state_find(headcount_session, *headcount_item).is_some_and(
                |(headcount_state, headcount_owner)| match headcount_match_kind {
                    HeadcountMatchKind::HeadcountMatchRenewal => {
                        headcount_restart_check(headcount_state)
                    }
                    HeadcountMatchKind::HeadcountMatchCancellation => {
                        headcount_cancel_check(headcount_state, headcount_owner)
                    }
                    HeadcountMatchKind::HeadcountMatchCompletion => {
                        headcount_state == HeadcountCondition::HeadcountConditionCompletion
                    }
                },
            )
        })
        .collect()
}

pub(super) fn headcount_offer_read(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> HeadcountOffer {
    let Some((headcount_condition, headcount_keeper)) =
        headcount_state_find(headcount_session, headcount_identity)
    else {
        return HeadcountOffer::HeadcountOfferAbsence;
    };
    let headcount_match_kind = if headcount_restart_check(headcount_condition) {
        HeadcountMatchKind::HeadcountMatchRenewal
    } else if headcount_cancel_check(headcount_condition, headcount_keeper) {
        HeadcountMatchKind::HeadcountMatchCancellation
    } else {
        return HeadcountOffer::HeadcountOfferAbsence;
    };
    let headcount_count =
        headcount_matching_read(headcount_session, headcount_identity, headcount_match_kind).len();
    if headcount_count == 0 {
        return HeadcountOffer::HeadcountOfferAbsence;
    }
    match headcount_match_kind {
        HeadcountMatchKind::HeadcountMatchRenewal => {
            HeadcountOffer::HeadcountOfferRenewal(headcount_count)
        }
        HeadcountMatchKind::HeadcountMatchCancellation => {
            HeadcountOffer::HeadcountOfferCancellation(headcount_count)
        }
        HeadcountMatchKind::HeadcountMatchCompletion => HeadcountOffer::HeadcountOfferAbsence,
    }
}

pub(super) fn headcount_relay_read(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> Vec<[u8; 16]> {
    let Some((HeadcountCondition::HeadcountConditionCompletion, _)) =
        headcount_state_find(headcount_session, headcount_identity)
    else {
        return Vec::new();
    };
    headcount_matching_read(
        headcount_session,
        headcount_identity,
        HeadcountMatchKind::HeadcountMatchCompletion,
    )
}

pub(super) fn headcount_restart_read(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> Vec<[u8; 16]> {
    headcount_matching_read(
        headcount_session,
        headcount_identity,
        HeadcountMatchKind::HeadcountMatchRenewal,
    )
}

pub(super) fn headcount_cancel_read(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> (Vec<[u8; 16]>, Vec<[u8; 16]>) {
    let mut headcount_backlog = Vec::new();
    let mut headcount_running = Vec::new();
    for headcount_item in headcount_list_read(headcount_session, headcount_identity) {
        match headcount_state_find(headcount_session, headcount_item) {
            Some((HeadcountCondition::HeadcountPendingCondition, _)) => {
                headcount_backlog.push(headcount_item);
            }
            Some((HeadcountCondition::HeadcountConditionRunning, headcount_keeper))
                if headcount_keeper != HeadcountKeeper::HeadcountKeeperStranger =>
            {
                headcount_running.push(headcount_item);
            }
            _ => {}
        }
    }
    (headcount_backlog, headcount_running)
}
