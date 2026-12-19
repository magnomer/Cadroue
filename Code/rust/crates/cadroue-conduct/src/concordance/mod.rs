pub mod contract;

use alloc::vec::Vec;

use cadroue_workbench::concordance::ConcordanceEntrance as WorkbenchEntrance;
use cadroue_workbench::concordance::contract::{
    ConcordanceCommand, ConcordanceContract as _, ConcordanceEntry, ConcordanceRefusal,
    ConcordanceScope,
};

use crate::concordance::contract::{
    ConcordanceEntriesItem, ConcordanceEntriesSink, ConcordanceEntryItem,
};
use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{conduct_string_build, conduct_string_send, conduct_wide_read};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_course_start(
    conduct_session: *mut ConductSession,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance
        .concordance_course_start(&mut conduct_session.conduct_atelier.atelier_concordance)
    {
        Ok(concordance_flag) => u8::from(concordance_flag),
        Err(concordance_refusal) => unsafe {
            concordance_refusal_send(
                concordance_refusal,
                concordance_detail_context,
                concordance_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_snapshot_read(
    conduct_session: *const ConductSession,
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let concordance_entries = WorkbenchEntrance
        .concordance_snapshot_read(&conduct_session.conduct_atelier.atelier_concordance);
    unsafe {
        concordance_entries_send(&concordance_entries, concordance_context, concordance_sink)
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_draft_read(
    conduct_session: *const ConductSession,
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let concordance_result = WorkbenchEntrance
        .concordance_draft_read(&conduct_session.conduct_atelier.atelier_concordance);
    unsafe {
        concordance_result_send(
            concordance_result,
            concordance_context,
            concordance_sink,
            concordance_detail_context,
            concordance_detail_sink,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_binding_set(
    conduct_session: *mut ConductSession,
    concordance_action_code: u8,
    concordance_gesture_unit: *const u16,
    concordance_gesture_length: usize,
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let Some(concordance_command) = concordance_action_read(concordance_action_code) else {
        return unsafe {
            concordance_refusal_send(
                ConcordanceRefusal::ConcordanceInvalidRefusal,
                concordance_detail_context,
                concordance_detail_sink,
            )
        };
    };
    let concordance_gesture =
        unsafe { conduct_wide_read(concordance_gesture_unit, concordance_gesture_length) };
    let concordance_result = WorkbenchEntrance.concordance_binding_set(
        &mut conduct_session.conduct_atelier.atelier_concordance,
        concordance_command,
        &concordance_gesture,
    );
    unsafe {
        concordance_result_send(
            concordance_result,
            concordance_context,
            concordance_sink,
            concordance_detail_context,
            concordance_detail_sink,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_default_apply(
    conduct_session: *mut ConductSession,
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let concordance_result = WorkbenchEntrance
        .concordance_default_apply(&mut conduct_session.conduct_atelier.atelier_concordance);
    unsafe {
        concordance_result_send(
            concordance_result,
            concordance_context,
            concordance_sink,
            concordance_detail_context,
            concordance_detail_sink,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_course_commit(
    conduct_session: *mut ConductSession,
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let concordance_result = WorkbenchEntrance
        .concordance_course_commit(&mut conduct_session.conduct_atelier.atelier_concordance);
    unsafe {
        concordance_result_send(
            concordance_result,
            concordance_context,
            concordance_sink,
            concordance_detail_context,
            concordance_detail_sink,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_course_cancel(
    conduct_session: *mut ConductSession,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance
        .concordance_course_cancel(&mut conduct_session.conduct_atelier.atelier_concordance)
    {
        Ok(()) => 1,
        Err(concordance_refusal) => unsafe {
            concordance_refusal_send(
                concordance_refusal,
                concordance_detail_context,
                concordance_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn concordance_course_close(conduct_session: *mut ConductSession) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    u8::from(
        WorkbenchEntrance
            .concordance_course_close(&mut conduct_session.conduct_atelier.atelier_concordance),
    )
}

unsafe fn concordance_result_send(
    concordance_result: Result<Vec<ConcordanceEntry>, ConcordanceRefusal>,
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    match concordance_result {
        Ok(concordance_entries) => {
            unsafe {
                concordance_entries_send(
                    &concordance_entries,
                    concordance_context,
                    concordance_sink,
                );
            }
            1
        }
        Err(concordance_refusal) => unsafe {
            concordance_refusal_send(
                concordance_refusal,
                concordance_detail_context,
                concordance_detail_sink,
            )
        },
    }
}

unsafe fn concordance_refusal_send(
    concordance_refusal: ConcordanceRefusal,
    concordance_detail_context: isize,
    concordance_detail_sink: ConductStringSink,
) -> u8 {
    let (concordance_code, concordance_detail) = match concordance_refusal {
        ConcordanceRefusal::ConcordanceAbsenceRefusal => (2, None),
        ConcordanceRefusal::ConcordanceReadRefusal(concordance_detail) => {
            (3, Some(concordance_detail))
        }
        ConcordanceRefusal::ConcordanceWriteRefusal(concordance_detail) => {
            (4, Some(concordance_detail))
        }
        ConcordanceRefusal::ConcordanceCorruptRefusal => (5, None),
        ConcordanceRefusal::ConcordanceInvalidRefusal => (6, None),
    };
    if let Some(concordance_detail) = concordance_detail {
        unsafe {
            conduct_string_send(
                concordance_detail_context,
                concordance_detail_sink,
                &concordance_detail,
            );
        }
    }
    concordance_code
}

unsafe fn concordance_entries_send(
    concordance_entries: &[ConcordanceEntry],
    concordance_context: isize,
    concordance_sink: ConcordanceEntriesSink,
) {
    let concordance_items: Vec<ConcordanceEntryItem> = concordance_entries
        .iter()
        .map(|concordance_entry| ConcordanceEntryItem {
            concordance_entry_action: concordance_action_write(
                concordance_entry.concordance_command,
            ),
            concordance_entry_scope: match concordance_entry.concordance_scope {
                ConcordanceScope::ConcordanceGlobalScope => 0,
                ConcordanceScope::ConcordanceTabScope => 1,
                ConcordanceScope::ConcordancePlaybackScope => 2,
                ConcordanceScope::ConcordanceDivisionScope => 3,
            },
            concordance_entry_gesture: conduct_string_build(&concordance_entry.concordance_gesture),
        })
        .collect();
    let concordance_batch = ConcordanceEntriesItem {
        concordance_entry_pointer: concordance_items.as_ptr(),
        concordance_entry_count: concordance_items.len(),
    };
    unsafe { concordance_sink(concordance_context, &concordance_batch) };
}

fn concordance_action_write(concordance_command: ConcordanceCommand) -> u8 {
    match concordance_command {
        ConcordanceCommand::ConcordanceGuideAction => 0,
        ConcordanceCommand::ConcordanceToggleAction => 1,
        ConcordanceCommand::ConcordanceClearanceAction => 2,
        ConcordanceCommand::ConcordanceReversalAction => 3,
        ConcordanceCommand::ConcordanceRestorationAction => 4,
        ConcordanceCommand::ConcordanceReleaseAction => 5,
        ConcordanceCommand::ConcordanceEnlargementAction => 6,
        ConcordanceCommand::ConcordanceReductionAction => 7,
        ConcordanceCommand::ConcordancePreviousAction => 8,
        ConcordanceCommand::ConcordanceNearestAction => 9,
        ConcordanceCommand::ConcordanceNextAction => 10,
        ConcordanceCommand::ConcordanceAdditionAction => 11,
        ConcordanceCommand::ConcordanceOriginAction => 12,
        ConcordanceCommand::ConcordanceDivisionAction => 13,
        ConcordanceCommand::ConcordanceEndAction => 14,
        ConcordanceCommand::ConcordanceDeletionAction => 15,
        ConcordanceCommand::ConcordanceTitleAction => 16,
    }
}

fn concordance_action_read(concordance_code: u8) -> Option<ConcordanceCommand> {
    match concordance_code {
        0 => Some(ConcordanceCommand::ConcordanceGuideAction),
        1 => Some(ConcordanceCommand::ConcordanceToggleAction),
        2 => Some(ConcordanceCommand::ConcordanceClearanceAction),
        3 => Some(ConcordanceCommand::ConcordanceReversalAction),
        4 => Some(ConcordanceCommand::ConcordanceRestorationAction),
        5 => Some(ConcordanceCommand::ConcordanceReleaseAction),
        6 => Some(ConcordanceCommand::ConcordanceEnlargementAction),
        7 => Some(ConcordanceCommand::ConcordanceReductionAction),
        8 => Some(ConcordanceCommand::ConcordancePreviousAction),
        9 => Some(ConcordanceCommand::ConcordanceNearestAction),
        10 => Some(ConcordanceCommand::ConcordanceNextAction),
        11 => Some(ConcordanceCommand::ConcordanceAdditionAction),
        12 => Some(ConcordanceCommand::ConcordanceOriginAction),
        13 => Some(ConcordanceCommand::ConcordanceDivisionAction),
        14 => Some(ConcordanceCommand::ConcordanceEndAction),
        15 => Some(ConcordanceCommand::ConcordanceDeletionAction),
        16 => Some(ConcordanceCommand::ConcordanceTitleAction),
        _ => None,
    }
}
