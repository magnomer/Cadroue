use crate::headcount::contract::{
    HeadcountAdvance, HeadcountCondition, HeadcountKeeper, HeadcountLine, HeadcountReading,
    HeadcountView,
};
use crate::headcount::{HeadcountSession, pick};

pub(super) fn headcount_lines_read<'reading>(
    headcount_reading: &'reading HeadcountReading,
    headcount_batch: Option<[u8; 16]>,
) -> impl Iterator<Item = &'reading HeadcountLine> {
    headcount_reading
        .headcount_reading_sheets
        .iter()
        .filter(move |headcount_sheet| {
            headcount_batch
                .is_none_or(|headcount_key| headcount_sheet.headcount_batch == headcount_key)
        })
        .flat_map(|headcount_sheet| headcount_sheet.headcount_folios.iter())
        .flat_map(|headcount_folio| headcount_folio.headcount_lines.iter())
}

pub(super) fn headcount_view_read(headcount_session: &HeadcountSession) -> HeadcountView {
    let mut headcount_sheets = headcount_session
        .headcount_reading
        .headcount_reading_sheets
        .clone();
    for headcount_sheet in &mut headcount_sheets {
        headcount_sheet.headcount_selection =
            pick::headcount_batch_check(headcount_session, headcount_sheet.headcount_batch);
        for headcount_line in headcount_sheet
            .headcount_folios
            .iter_mut()
            .flat_map(|headcount_folio| &mut headcount_folio.headcount_lines)
        {
            if headcount_line.headcount_condition == HeadcountCondition::HeadcountConditionRunning
                && let Some(headcount_advance) =
                    headcount_advance_find(headcount_session, headcount_line.headcount_identity)
            {
                headcount_line.headcount_fraction = headcount_advance.headcount_fraction;
            }
            headcount_line.headcount_selection =
                pick::headcount_line_check(headcount_session, headcount_line.headcount_identity);
        }
    }
    HeadcountView { headcount_sheets }
}

pub(super) fn headcount_advance_find(
    headcount_session: &HeadcountSession,
    headcount_identity: [u8; 16],
) -> Option<&HeadcountAdvance> {
    headcount_session
        .headcount_advance
        .iter()
        .find(|headcount_advance| headcount_advance.headcount_identity == headcount_identity)
}

pub(super) fn headcount_restart_check(headcount_condition: HeadcountCondition) -> bool {
    matches!(
        headcount_condition,
        HeadcountCondition::HeadcountConditionCancellation
            | HeadcountCondition::HeadcountConditionFailure
            | HeadcountCondition::HeadcountUnresolvedCondition
            | HeadcountCondition::HeadcountConditionBlockage
    )
}

pub(super) fn headcount_cancel_check(
    headcount_condition: HeadcountCondition,
    headcount_keeper: HeadcountKeeper,
) -> bool {
    match headcount_condition {
        HeadcountCondition::HeadcountPendingCondition => true,
        HeadcountCondition::HeadcountConditionRunning => {
            headcount_keeper != HeadcountKeeper::HeadcountKeeperStranger
        }
        _ => false,
    }
}
