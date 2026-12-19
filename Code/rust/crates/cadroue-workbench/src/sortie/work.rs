use alloc::{sync::Arc, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;

use crate::sortie::contract::{
    SortieDrain, SortiePendingNotice, SortieReceiptState, SortieRefusal, SortieRelayOrder,
    SortieRowStatus, SortieStartRefusal, SortieStartState, SortieWorkPage, SortieWorkReceipt,
    SortieWorkRow, SortieWorkSummary,
};

use super::session::{SortieRetainedReceipt, SortieSession};

const SORTIE_PAGE_SIZE: usize = 16;
const SORTIE_RECEIPT_DURATION: u64 = 60_000;

pub(super) fn sortie_operation_check(sortie_session: &SortieSession, sortie_tab: [u8; 16]) -> bool {
    sortie_slot_find(sortie_session)
        .is_some_and(|(_, sortie_active_tab)| sortie_active_tab == sortie_tab)
}

fn sortie_slot_find(sortie_session: &SortieSession) -> Option<(u64, [u8; 16])> {
    sortie_session
        .sortie_operation
        .as_ref()
        .map(|sortie_entry| {
            (
                sortie_entry.sortie_active_serial,
                sortie_entry.sortie_active_tab,
            )
        })
        .or(sortie_session.sortie_reservation)
}

pub(super) fn sortie_receipt_record(
    sortie_session: &mut SortieSession,
    sortie_tab: [u8; 16],
    sortie_serial: u64,
    sortie_work_receipt: SortieWorkReceipt,
    sortie_moment: u64,
) {
    let Some(sortie_operation) = sortie_session.sortie_operation.take_if(|sortie_entry| {
        sortie_entry.sortie_active_serial == sortie_serial
            && sortie_entry.sortie_active_tab == sortie_tab
    }) else {
        return;
    };
    let sortie_plan_refusal = sortie_operation.sortie_active_refusal;
    sortie_session
        .sortie_barriers
        .push(sortie_operation.sortie_active_token);
    sortie_receipt_save(
        sortie_session,
        sortie_tab,
        sortie_serial,
        sortie_work_receipt,
        sortie_moment,
        sortie_operation.sortie_active_generation,
        sortie_plan_refusal,
    );
    sortie_session.sortie_notices.clear();
    sortie_session.sortie_notices.push(SortiePendingNotice);
}

fn sortie_receipt_save(
    sortie_session: &mut SortieSession,
    sortie_tab: [u8; 16],
    sortie_serial: u64,
    sortie_work_receipt: SortieWorkReceipt,
    sortie_moment: u64,
    sortie_generation: u64,
    sortie_plan_refusal: Option<SortieRefusal>,
) {
    let sortie_retained_rows =
        sortie_rows_normalize(sortie_work_receipt.sortie_receipt_rows, sortie_plan_refusal);
    let sortie_retained_summary = sortie_summary_normalize(
        sortie_work_receipt.sortie_receipt_summary,
        sortie_serial,
        sortie_tab,
        sortie_retained_rows.len(),
        sortie_plan_refusal,
    );
    sortie_session.sortie_receipt = Some(SortieRetainedReceipt {
        sortie_retained_summary,
        sortie_retained_rows,
        sortie_receipt_generation: sortie_generation,
        sortie_receipt_expiry: sortie_moment.saturating_add(SORTIE_RECEIPT_DURATION),
    });
}

pub(super) fn sortie_cohort_finish(
    sortie_session: &mut SortieSession,
    sortie_tab: [u8; 16],
    sortie_receipt: SortieWorkReceipt,
    sortie_moment: u64,
) -> usize {
    let sortie_count = sortie_receipt.sortie_receipt_summary.sortie_summary_jobs;
    if let Some(sortie_serial) = sortie_session.sortie_serial {
        sortie_session.sortie_serial = sortie_serial.checked_add(1);
        sortie_receipt_save(
            sortie_session,
            sortie_tab,
            sortie_serial,
            sortie_receipt,
            sortie_moment,
            sortie_session.sortie_generation,
            None,
        );
    }
    sortie_count
}

pub(super) fn sortie_receipt_select(
    sortie_session: &SortieSession,
    sortie_serial: u64,
    sortie_page: u64,
    sortie_moment: u64,
) -> Result<SortieReceiptState, SortieRefusal> {
    let sortie_receipt = sortie_session
        .sortie_receipt
        .as_ref()
        .filter(|sortie_entry| {
            sortie_moment < sortie_entry.sortie_receipt_expiry
                && sortie_entry.sortie_receipt_generation == sortie_session.sortie_generation
        });
    let sortie_slot = sortie_slot_find(sortie_session);
    if sortie_serial == 0 {
        if sortie_page > 0 {
            return Err(SortieRefusal::SortieRefusalIdentifier);
        }
        let (sortie_pending_serial, sortie_pending_tab) = sortie_slot
            .filter(|(sortie_number, _)| *sortie_number > 0)
            .unwrap_or((0, [0; 16]));
        let (sortie_retained_serial, sortie_retained_tab) = sortie_receipt
            .map(|sortie_entry| {
                (
                    sortie_entry.sortie_retained_summary.sortie_summary_serial,
                    sortie_entry.sortie_retained_summary.sortie_summary_tab,
                )
            })
            .unwrap_or((0, [0; 16]));
        return Ok(SortieReceiptState::SortieReceiptDiscovery {
            sortie_pending_serial,
            sortie_pending_tab,
            sortie_retained_serial,
            sortie_retained_tab,
        });
    }
    if let Some((sortie_number, sortie_operation_tab)) = sortie_slot
        && sortie_number == sortie_serial
    {
        return Ok(SortieReceiptState::SortieReceiptOperation {
            sortie_operation_serial: sortie_serial,
            sortie_operation_tab,
        });
    }
    if let Some(sortie_entry) = sortie_receipt
        && sortie_entry.sortie_retained_summary.sortie_summary_serial == sortie_serial
    {
        if sortie_page == 0 {
            return Ok(SortieReceiptState::SortieReceiptSummary(
                sortie_entry.sortie_retained_summary.clone(),
            ));
        }
        return sortie_page_read(sortie_entry, sortie_serial, sortie_page)
            .map(SortieReceiptState::SortieReceiptPage);
    }
    Ok(SortieReceiptState::SortieReceiptSupersession(sortie_serial))
}

pub(super) fn sortie_receipt_clear(sortie_session: &mut SortieSession, sortie_moment: u64) -> bool {
    let sortie_expiry_flag = sortie_session
        .sortie_receipt
        .as_ref()
        .is_some_and(|sortie_receipt| {
            sortie_moment >= sortie_receipt.sortie_receipt_expiry
                || sortie_receipt.sortie_receipt_generation != sortie_session.sortie_generation
        });
    if sortie_expiry_flag {
        sortie_session.sortie_receipt = None;
    }
    sortie_expiry_flag
}

pub(super) fn sortie_drain_remove(
    sortie_session: &mut SortieSession,
) -> (SortieDrain, Option<MarshalToken>) {
    let mut sortie_drain_tokens = core::mem::take(&mut sortie_session.sortie_barriers);
    let sortie_cancel_token = sortie_session
        .sortie_operation
        .take()
        .map(|sortie_entry| sortie_entry.sortie_active_token);
    sortie_drain_tokens.extend(sortie_cancel_token);
    sortie_session.sortie_reservation = None;
    let sortie_drain_supply =
        (!sortie_drain_tokens.is_empty()).then(|| Arc::clone(&sortie_session.sortie_supply));
    (
        SortieDrain {
            sortie_drain_supply,
            sortie_drain_tokens,
        },
        sortie_cancel_token,
    )
}

fn sortie_page_read(
    sortie_receipt: &SortieRetainedReceipt,
    sortie_serial: u64,
    sortie_page: u64,
) -> Result<SortieWorkPage, SortieRefusal> {
    let Some(sortie_offset) = sortie_page
        .checked_sub(1)
        .and_then(|sortie_index| sortie_index.checked_mul(SORTIE_PAGE_SIZE as u64))
        .and_then(|sortie_offset| usize::try_from(sortie_offset).ok())
    else {
        return Err(SortieRefusal::SortieRefusalIdentifier);
    };
    if sortie_offset >= sortie_receipt.sortie_retained_rows.len() {
        return Err(SortieRefusal::SortieRefusalIdentifier);
    }
    let sortie_end = sortie_offset
        .saturating_add(SORTIE_PAGE_SIZE)
        .min(sortie_receipt.sortie_retained_rows.len());
    let sortie_page_rows = sortie_receipt
        .sortie_retained_rows
        .get(sortie_offset..sortie_end)
        .map(<[_]>::to_vec)
        .unwrap_or_default();
    let sortie_page_count = sortie_receipt
        .sortie_retained_rows
        .len()
        .div_ceil(SORTIE_PAGE_SIZE) as u64;
    Ok(SortieWorkPage {
        sortie_page_serial: sortie_serial,
        sortie_page_tab: sortie_receipt.sortie_retained_summary.sortie_summary_tab,
        sortie_page_number: sortie_page,
        sortie_page_count,
        sortie_page_total: sortie_receipt.sortie_retained_rows.len(),
        sortie_page_rows,
    })
}

fn sortie_rows_normalize(
    mut sortie_rows: Vec<SortieWorkRow>,
    sortie_plan_refusal: Option<SortieRefusal>,
) -> Vec<SortieWorkRow> {
    if let Some(sortie_refusal) = sortie_plan_refusal {
        for sortie_row in &mut sortie_rows {
            if matches!(
                sortie_row.sortie_row_status,
                SortieRowStatus::SortieRowRefusal(_)
            ) && sortie_row.sortie_row_reason.is_none()
            {
                sortie_row.sortie_row_reason = Some(sortie_refusal);
            }
        }
    }
    sortie_rows
}

fn sortie_summary_normalize(
    mut sortie_summary: SortieWorkSummary,
    sortie_serial: u64,
    sortie_tab: [u8; 16],
    sortie_rows: usize,
    sortie_plan_refusal: Option<SortieRefusal>,
) -> SortieWorkSummary {
    sortie_summary.sortie_summary_serial = sortie_serial;
    sortie_summary.sortie_summary_tab = sortie_tab;
    sortie_summary.sortie_summary_rows = sortie_rows;
    if sortie_summary.sortie_summary_reason.is_none() {
        sortie_summary.sortie_summary_reason = sortie_plan_refusal;
    }
    sortie_summary
}

pub(super) fn sortie_overlap_check(
    sortie_session: &SortieSession,
    sortie_order: SortieRelayOrder,
) -> Result<SortieRelayOrder, SortieStartState> {
    if let Some((sortie_serial, sortie_tab)) = sortie_slot_find(sortie_session) {
        let sortie_slot = (sortie_serial > 0).then_some((sortie_serial, sortie_tab));
        return Err(sortie_rejection_build(
            SortieStartRefusal::SortieStartOverlap,
            sortie_slot,
        ));
    }
    Ok(sortie_order)
}

pub(super) fn sortie_rejection_build(
    sortie_start_reason: SortieStartRefusal,
    sortie_slot: Option<(u64, [u8; 16])>,
) -> SortieStartState {
    SortieStartState::SortieStartRejection {
        sortie_start_reason,
        sortie_start_serial: sortie_slot.map(|(sortie_serial, _)| sortie_serial),
        sortie_start_tab: sortie_slot.map(|(_, sortie_tab)| sortie_tab),
    }
}
