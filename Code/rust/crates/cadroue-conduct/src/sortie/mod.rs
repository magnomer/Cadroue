pub mod contract;
mod convert;

use crate::conduct::{conduct_option_read, conduct_string_build, conduct_wide_read};
use alloc::vec::Vec;
use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::sortie::SortieEntrance as WorkbenchEntrance;
use cadroue_workbench::sortie::contract::{
    SortieContract, SortieGesture, SortieReceiptState, SortieRefusal, SortieStartState,
};

use crate::conduct::contract::ConductSession;
use crate::sortie::contract::*;
use crate::sortie::convert::*;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_read(
    conduct_session: *const ConductSession,
    sortie_tab: *const [u8; 16],
    conduct_context: isize,
    sortie_sink: SortieFaceSink,
) -> u8 {
    let atelier_session = &unsafe { &*conduct_session }.conduct_atelier;
    match WorkbenchEntrance.sortie_face_read(
        &atelier_session.atelier_rack.atelier_sortie,
        &atelier_session.atelier_quire,
        unsafe { *sortie_tab },
    ) {
        Ok(sortie_face) => unsafe { sortie_face_send(sortie_face, conduct_context, sortie_sink) },
        Err(sortie_reason) => sortie_reason_convert(sortie_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_preview_read(
    conduct_session: *const ConductSession,
    sortie_tab: *const [u8; 16],
    conduct_context: isize,
    sortie_sink: SortiePreviewSink,
) {
    let atelier_rack = &unsafe { &*conduct_session }.conduct_atelier.atelier_rack;
    let (sortie_picture, sortie_sound) = WorkbenchEntrance.sortie_preview_read(
        &atelier_rack.atelier_sortie,
        &atelier_rack.atelier_regimen,
        &atelier_rack.atelier_itinerary,
        unsafe { *sortie_tab },
    );
    let sortie_preview = SortiePreviewItem {
        sortie_picture: conduct_string_build(&sortie_picture),
        sortie_sound: conduct_string_build(&sortie_sound),
    };
    unsafe { sortie_sink(conduct_context, &sortie_preview) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_target_select(
    conduct_session: *mut ConductSession,
    sortie_tab: *const [u8; 16],
    sortie_kind: u8,
    sortie_destination: *const [u8; 16],
    sortie_count: *mut usize,
) -> u8 {
    let sortie_target = match sortie_target_convert(sortie_kind, unsafe { *sortie_destination }) {
        Ok(sortie_target) => sortie_target,
        Err(sortie_reason) => {
            return sortie_status_convert(Err(sortie_reason), unsafe { &mut *sortie_count });
        }
    };
    let atelier_session = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let sortie_result = WorkbenchEntrance.sortie_target_select(
        &mut atelier_session.atelier_rack.atelier_sortie,
        &atelier_session.atelier_quire,
        unsafe { *sortie_tab },
        sortie_target,
    );
    sortie_status_convert(sortie_result, unsafe { &mut *sortie_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_automation_set(
    conduct_session: *mut ConductSession,
    sortie_tab: *const [u8; 16],
    sortie_automation: u8,
    sortie_count: *mut usize,
) -> u8 {
    let atelier_session = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let sortie_result = WorkbenchEntrance.sortie_automation_set(
        &mut atelier_session.atelier_rack.atelier_sortie,
        &atelier_session.atelier_quire,
        unsafe { *sortie_tab },
        sortie_automation != 0,
    );
    sortie_status_convert(sortie_result, unsafe { &mut *sortie_count })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_start(
    conduct_session: *mut ConductSession,
    sortie_tab: *const [u8; 16],
    sortie_title: *const u16,
    sortie_title_length: usize,
    sortie_gesture: u8,
    sortie_count: *mut usize,
) -> u8 {
    let sortie_gesture = match sortie_gesture {
        0 => SortieGesture::SortieGestureList,
        1 => SortieGesture::SortieGestureExecution,
        _ => return sortie_refusal_convert(SortieRefusal::SortieRefusalIncompatibility),
    };
    let conduct_session = unsafe { &mut *conduct_session };
    let sortie_tab = unsafe { *sortie_tab };
    let sortie_title = unsafe { conduct_wide_read(sortie_title, sortie_title_length) };
    match AtelierEntrance.sortie_start(
        &mut conduct_session.conduct_atelier,
        sortie_tab,
        &sortie_title,
        sortie_gesture,
        conduct_session.conduct_gate.as_deref(),
    ) {
        Ok(sortie_number) => {
            unsafe { *sortie_count = sortie_number };
            0
        }
        Err(sortie_reason) => sortie_refusal_convert(sortie_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_totality_start(
    conduct_session: *mut ConductSession,
    sortie_tab: *const [u8; 16],
    sortie_title: *const u16,
    sortie_title_length: usize,
    sortie_output: *mut SortieAdmission,
) -> u8 {
    let atelier_session = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let sortie_tab = unsafe { *sortie_tab };
    let sortie_title = unsafe { conduct_wide_read(sortie_title, sortie_title_length) };
    let sortie_result =
        AtelierEntrance.sortie_totality_start(atelier_session, sortie_tab, &sortie_title);
    let sortie_output = unsafe { &mut *sortie_output };
    match sortie_result {
        Ok(SortieStartState::SortieStartAcceptance {
            sortie_start_serial,
            ..
        }) => {
            sortie_output.sortie_serial = sortie_start_serial;
            0
        }
        Ok(SortieStartState::SortieStartRejection {
            sortie_start_serial,
            sortie_start_reason,
            ..
        }) => {
            sortie_output.sortie_serial = conduct_option_read(sortie_start_serial).conduct_value;
            sortie_start_convert(sortie_start_reason)
        }
        Err(sortie_reason) => sortie_refusal_convert(sortie_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn sortie_receipt_read(
    conduct_session: *const ConductSession,
    sortie_serial: u64,
    sortie_page: u64,
    sortie_context: isize,
    sortie_sink: SortieReceiptSink,
) -> u8 {
    let atelier_session = &unsafe { &*conduct_session }.conduct_atelier;
    let sortie_receipt = match WorkbenchEntrance.sortie_receipt_read(
        &atelier_session.atelier_rack.atelier_sortie,
        sortie_serial,
        sortie_page,
    ) {
        Ok(sortie_receipt) => sortie_receipt,
        Err(sortie_reason) => return sortie_refusal_convert(sortie_reason),
    };
    let mut sortie_item = SortieReceiptItem::default();
    let sortie_list: Vec<_>;
    match &sortie_receipt {
        SortieReceiptState::SortieReceiptDiscovery {
            sortie_pending_serial,
            sortie_pending_tab,
            sortie_retained_serial,
            sortie_retained_tab,
        } => {
            sortie_item.sortie_pending_serial = *sortie_pending_serial;
            sortie_item.sortie_pending_tab = *sortie_pending_tab;
            sortie_item.sortie_serial = *sortie_retained_serial;
            sortie_item.sortie_tab = *sortie_retained_tab;
        }
        SortieReceiptState::SortieReceiptOperation {
            sortie_operation_serial,
            sortie_operation_tab,
        } => {
            sortie_item.sortie_kind = 1;
            sortie_item.sortie_serial = *sortie_operation_serial;
            sortie_item.sortie_tab = *sortie_operation_tab;
        }
        SortieReceiptState::SortieReceiptSupersession(sortie_serial) => {
            sortie_item.sortie_kind = 2;
            sortie_item.sortie_serial = *sortie_serial;
        }
        SortieReceiptState::SortieReceiptSummary(sortie_summary) => {
            sortie_item.sortie_kind = 3;
            sortie_item.sortie_serial = sortie_summary.sortie_summary_serial;
            sortie_item.sortie_tab = sortie_summary.sortie_summary_tab;
            sortie_item.sortie_jobs = sortie_summary.sortie_summary_jobs;
            sortie_item.sortie_omission = sortie_summary.sortie_summary_omission;
            sortie_item.sortie_refusal = sortie_summary.sortie_summary_refusal;
            sortie_item.sortie_uncertainty = sortie_summary.sortie_summary_uncertainty;
            sortie_item.sortie_total = sortie_summary.sortie_summary_rows;
            sortie_item.sortie_ending = sortie_summary.sortie_summary_ending as u8;
            sortie_item.sortie_gesture = match sortie_summary.sortie_summary_gesture {
                SortieGesture::SortieGestureList => 0,
                SortieGesture::SortieGestureExecution => 1,
                SortieGesture::SortieGestureTotality => 2,
            };
            sortie_item.sortie_reason = sortie_summary
                .sortie_summary_reason
                .map_or(0, sortie_refusal_convert);
            let sortie_path = conduct_option_read(
                sortie_summary
                    .sortie_summary_path
                    .as_deref()
                    .map(conduct_string_build),
            );
            sortie_item.sortie_path_presence = sortie_path.conduct_presence;
            sortie_item.sortie_path = sortie_path.conduct_value;
        }
        SortieReceiptState::SortieReceiptPage(sortie_page) => {
            sortie_item.sortie_kind = 4;
            sortie_item.sortie_serial = sortie_page.sortie_page_serial;
            sortie_item.sortie_tab = sortie_page.sortie_page_tab;
            sortie_item.sortie_page_count = sortie_page.sortie_page_count;
            sortie_item.sortie_total = sortie_page.sortie_page_total;
            sortie_list = sortie_page
                .sortie_page_rows
                .iter()
                .map(|sortie_row| {
                    let (sortie_status, sortie_skip) =
                        sortie_status_read(sortie_row.sortie_row_status);
                    SortieRowItem {
                        sortie_ordinal: sortie_row.sortie_row_ordinal,
                        sortie_path: conduct_string_build(&sortie_row.sortie_row_path),
                        sortie_group: conduct_string_build(
                            sortie_row.sortie_row_group.as_deref().unwrap_or(""),
                        ),
                        sortie_jobs: sortie_row.sortie_row_jobs,
                        sortie_status,
                        sortie_skip,
                        sortie_reason: sortie_row
                            .sortie_row_reason
                            .map_or(0, sortie_refusal_convert),
                    }
                })
                .collect();
            sortie_item.sortie_row_pointer = sortie_list.as_ptr();
            sortie_item.sortie_row_count = sortie_list.len();
        }
    }
    unsafe { sortie_sink(sortie_context, &sortie_item) };
    0
}
