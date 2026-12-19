pub mod contract;
mod convert;
mod view;

use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::quire::QuireEntrance as QuireWork;
use cadroue_workbench::quire::contract::{QuireContract as _, QuireKind};
use cadroue_workbench::weir::WeirEntrance as WorkbenchEntrance;
use cadroue_workbench::weir::contract::{WeirContract as _, WeirReason, WeirSession};

use crate::conduct::conduct_wide_read;
use crate::conduct::contract::ConductSession;
use crate::weir::contract::{WeirRunItem, WeirViewSink};
use crate::weir::convert::*;

fn weir_channel_check(
    conduct_session: &ConductSession,
    weir_tab: [u8; 16],
) -> Result<(), WeirReason> {
    match QuireWork.quire_kind_read(&conduct_session.conduct_atelier.atelier_quire, weir_tab) {
        Some(QuireKind::QuireKindChannel) => Ok(()),
        Some(_) => Err(WeirReason::WeirReasonUnsuitability),
        None => Err(WeirReason::WeirReasonAbsence),
    }
}

fn weir_channel_seek(
    conduct_session: &mut ConductSession,
    weir_tab: [u8; 16],
) -> Result<&mut WeirSession, WeirReason> {
    weir_channel_check(conduct_session, weir_tab)?;
    Ok(&mut conduct_session.conduct_atelier.weir_session)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_read(
    conduct_session: *const ConductSession,
    weir_tab: *const [u8; 16],
    conduct_context: isize,
    weir_sink: WeirViewSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let weir_tab = unsafe { *weir_tab };
    if let Err(weir_reason) = weir_channel_check(conduct_session, weir_tab) {
        return weir_reason_convert(weir_reason);
    }
    let weir_board =
        WorkbenchEntrance.weir_read(&conduct_session.conduct_atelier.weir_session, weir_tab);
    let quire_titles = QuireWork.quire_titles_read(&conduct_session.conduct_atelier.atelier_quire);
    let weir_view = view::weir_view_build(weir_tab, weir_board, &quire_titles);
    unsafe { weir_view_send(weir_view, conduct_context, weir_sink) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_add(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_form: u8,
    weir_rule_output: *mut [u8; 16],
) -> u8 {
    let weir_form = match weir_form_convert(weir_form) {
        Ok(weir_form) => weir_form,
        Err(weir_reason) => return weir_reason_convert(weir_reason),
    };
    let weir_tab = unsafe { *weir_tab };
    let weir_session = match weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab) {
        Ok(weir_session) => weir_session,
        Err(weir_reason) => return weir_reason_convert(weir_reason),
    };
    match WorkbenchEntrance.weir_add(weir_session, weir_tab, weir_form) {
        Ok(weir_rule_id) => {
            unsafe { *weir_rule_output = weir_rule_id };
            1
        }
        Err(weir_reason) => weir_reason_convert(weir_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_remove(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
) -> u8 {
    let weir_tab = unsafe { *weir_tab };
    let weir_session = match weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab) {
        Ok(weir_session) => weir_session,
        Err(weir_reason) => return weir_reason_convert(weir_reason),
    };
    match WorkbenchEntrance.weir_remove(weir_session, weir_tab, unsafe { *weir_rule_id }) {
        Ok(()) => 1,
        Err(weir_reason) => weir_reason_convert(weir_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_select(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_selection_presence: u8,
    weir_selection_id: *const [u8; 16],
    weir_count: *mut usize,
) -> u8 {
    let weir_tab = unsafe { *weir_tab };
    let weir_selection = (weir_selection_presence != 0)
        .then(|| unsafe { *weir_selection_id })
        .filter(|weir_item| *weir_item != [0; 16]);
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_select(weir_session, weir_tab, weir_selection)
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_move(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_index: usize,
    weir_count: *mut usize,
) -> u8 {
    let weir_tab = unsafe { *weir_tab };
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_move(
                weir_session,
                weir_tab,
                unsafe { *weir_rule_id },
                weir_index,
            )
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_update(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_kind: u8,
    weir_value: *const u16,
    weir_value_length: usize,
    weir_count: *mut usize,
) -> u8 {
    let weir_kind = match weir_kind_convert(weir_kind) {
        Ok(weir_kind) => weir_kind,
        Err(weir_reason) => {
            return weir_status_convert(Err(weir_reason), unsafe { &mut *weir_count });
        }
    };
    let weir_tab = unsafe { *weir_tab };
    let weir_value = unsafe { conduct_wide_read(weir_value, weir_value_length) };
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_update(
                weir_session,
                weir_tab,
                unsafe { *weir_rule_id },
                weir_kind,
                &weir_value,
            )
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_change(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_kind: u8,
    weir_case: u8,
    weir_count: *mut usize,
) -> u8 {
    let weir_kind = match weir_kind_convert(weir_kind) {
        Ok(weir_kind) => weir_kind,
        Err(weir_reason) => {
            return weir_status_convert(Err(weir_reason), unsafe { &mut *weir_count });
        }
    };
    let weir_tab = unsafe { *weir_tab };
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_change(
                weir_session,
                weir_tab,
                unsafe { *weir_rule_id },
                weir_kind,
                weir_case != 0,
            )
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_attach(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_kind: u8,
    weir_join: u8,
    weir_count: *mut usize,
) -> u8 {
    let weir_kind = match weir_kind_convert(weir_kind) {
        Ok(weir_kind) => weir_kind,
        Err(weir_reason) => {
            return weir_status_convert(Err(weir_reason), unsafe { &mut *weir_count });
        }
    };
    let weir_join = match weir_join_convert(weir_join) {
        Ok(weir_join) => weir_join,
        Err(weir_reason) => {
            return weir_status_convert(Err(weir_reason), unsafe { &mut *weir_count });
        }
    };
    let weir_tab = unsafe { *weir_tab };
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_attach(
                weir_session,
                weir_tab,
                unsafe { *weir_rule_id },
                weir_kind,
                weir_join,
            )
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_parse(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_pattern: *const u16,
    weir_pattern_length: usize,
    weir_count: *mut usize,
) -> u8 {
    let weir_tab = unsafe { *weir_tab };
    let weir_pattern = unsafe { conduct_wide_read(weir_pattern, weir_pattern_length) };
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_parse(
                weir_session,
                weir_tab,
                unsafe { *weir_rule_id },
                &weir_pattern,
            )
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_match(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_whole_filename: u8,
    weir_count: *mut usize,
) -> u8 {
    let weir_tab = unsafe { *weir_tab };
    let weir_result =
        weir_channel_seek(unsafe { &mut *conduct_session }, weir_tab).and_then(|weir_session| {
            WorkbenchEntrance.weir_match(
                weir_session,
                weir_tab,
                unsafe { *weir_rule_id },
                weir_whole_filename != 0,
            )
        });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_send(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_rule_id: *const [u8; 16],
    weir_target_presence: u8,
    weir_target_tab: *const [u8; 16],
    weir_count: *mut usize,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let weir_tab = unsafe { *weir_tab };
    let weir_target = (weir_target_presence != 0).then(|| unsafe { *weir_target_tab });
    let weir_result = weir_channel_check(conduct_session, weir_tab).and_then(|()| {
        let weir_kind = weir_target.and_then(|weir_id| {
            QuireWork.quire_kind_read(&conduct_session.conduct_atelier.atelier_quire, weir_id)
        });
        let weir_destination = view::weir_destination_check(weir_tab, weir_target, weir_kind)?;
        WorkbenchEntrance.weir_send(
            &mut conduct_session.conduct_atelier.weir_session,
            weir_tab,
            unsafe { *weir_rule_id },
            weir_destination,
        )
    });
    weir_status_convert(weir_result, unsafe { &mut *weir_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn weir_run(
    conduct_session: *mut ConductSession,
    weir_tab: *const [u8; 16],
    weir_gesture: u8,
    weir_output: *mut WeirRunItem,
) -> u8 {
    let weir_gesture = match weir_gesture_convert(weir_gesture) {
        Ok(weir_gesture) => weir_gesture,
        Err(weir_reason) => return weir_reason_convert(weir_reason),
    };
    let conduct_session = unsafe { &mut *conduct_session };
    match AtelierEntrance.atelier_channel_run(
        &mut conduct_session.conduct_atelier,
        unsafe { *weir_tab },
        weir_gesture,
        conduct_session.conduct_gate.as_deref(),
    ) {
        Ok(sluice_summary) => {
            unsafe {
                *weir_output = WeirRunItem {
                    weir_run_count: sluice_summary.sluice_summary_count,
                    weir_run_total: sluice_summary.sluice_summary_total,
                    weir_run_remainder: sluice_summary.sluice_summary_remainder,
                    weir_run_fault: sluice_summary.sluice_summary_fault,
                    weir_run_cycle: sluice_summary.sluice_summary_cycle,
                };
            }
            1
        }
        Err(weir_reason) => weir_reason_convert(weir_reason),
    }
}
