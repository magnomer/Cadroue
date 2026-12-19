pub mod contract;
mod layout;

use alloc::boxed::Box;

use cadroue_workbench::atelier::{
    AtelierEntrance,
    contract::{AtelierContract as _, AtelierNotice},
};
use cadroue_workbench::diorama::DioramaEntrance as WorkbenchEntrance;
use cadroue_workbench::diorama::contract::{
    DioramaContract as _, DioramaExportInput, DioramaImportOrder, DioramaLoadStage,
    DioramaLoadTicket, DioramaRefusal, DioramaSnapshot, DioramaStatus, DioramaTabSnapshot,
};
use cadroue_workbench::quire::{QuireEntrance as QuireWorkbench, contract::QuireContract as _};
use cadroue_workbench::sortie::{SortieEntrance as SortieWorkbench, contract::SortieContract as _};
use cadroue_workbench::weir::{WeirEntrance as WeirWorkbench, contract::WeirContract as _};

use crate::conduct::{
    conduct_array_read, conduct_slice_read, conduct_string_build, conduct_string_send,
    conduct_wide_read,
    contract::{ConductSession, ConductStringSink},
};
use crate::diorama::contract::{
    DioramaLayoutItem, DioramaRestoreItem, DioramaRestoreSink, DioramaViewItem, DioramaViewSink,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_catalogue_load(
    conduct_session: *mut ConductSession,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance
        .diorama_catalogue_load(&mut conduct_session.conduct_atelier.diorama_session)
    {
        Ok(DioramaStatus::DioramaLoadedStatus) => 1,
        Ok(DioramaStatus::DioramaMissingStatus) => 2,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_startup_prepare(
    conduct_session: *const ConductSession,
    diorama_ticket_output: *mut *mut DioramaLoadTicket,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance
        .diorama_startup_prepare(&conduct_session.conduct_atelier.diorama_session)
    {
        Ok(Some(diorama_ticket)) => {
            unsafe { *diorama_ticket_output = Box::into_raw(Box::new(diorama_ticket)) };
            1
        }
        Ok(None) => 2,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_startup_save(
    conduct_session: *const ConductSession,
    diorama_pointer: *const DioramaLayoutItem,
    diorama_count: usize,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance
        .diorama_startup_save(&conduct_session.conduct_atelier.diorama_session, &unsafe {
            diorama_snapshot_build(conduct_session, diorama_pointer, diorama_count)
        }) {
        Ok(()) => 1,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_view_read(
    conduct_session: *const ConductSession,
    diorama_pointer: *const DioramaLayoutItem,
    diorama_count: usize,
    diorama_context: isize,
    diorama_sink: DioramaViewSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let diorama_snapshot =
        unsafe { diorama_snapshot_build(conduct_session, diorama_pointer, diorama_count) };
    let diorama_view = WorkbenchEntrance.diorama_view_read(
        &conduct_session.conduct_atelier.diorama_session,
        &diorama_snapshot,
    );
    let diorama_entries = conduct_array_read(&diorama_view.diorama_entry_list);
    let diorama_item = DioramaViewItem {
        diorama_entry_pointer: diorama_entries.as_ptr(),
        diorama_entry_count: diorama_entries.len(),
        diorama_active_name: conduct_string_build(&diorama_view.diorama_active_name),
        diorama_dirty_flag: u8::from(diorama_view.diorama_dirty_flag),
    };
    unsafe { diorama_sink(diorama_context, &diorama_item) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_scene_save(
    conduct_session: *mut ConductSession,
    diorama_pointer: *const DioramaLayoutItem,
    diorama_count: usize,
    diorama_name: *const u16,
    diorama_name_length: usize,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let diorama_name = unsafe { conduct_wide_read(diorama_name, diorama_name_length) };
    let diorama_snapshot =
        unsafe { diorama_snapshot_build(conduct_session, diorama_pointer, diorama_count) };
    match WorkbenchEntrance.diorama_scene_save(
        &mut conduct_session.conduct_atelier.diorama_session,
        &diorama_snapshot,
        &diorama_name,
    ) {
        Ok(_) => 1,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_load_prepare(
    conduct_session: *const ConductSession,
    diorama_name: *const u16,
    diorama_name_length: usize,
    diorama_busy_flag: u8,
    diorama_ticket_output: *mut *mut DioramaLoadTicket,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let diorama_name = unsafe { conduct_wide_read(diorama_name, diorama_name_length) };
    match WorkbenchEntrance.diorama_load_prepare(
        &conduct_session.conduct_atelier.diorama_session,
        &diorama_name,
        diorama_busy_flag != 0,
    ) {
        Ok(diorama_stage) => {
            let (diorama_code, diorama_ticket) = match diorama_stage {
                DioramaLoadStage::DioramaLoadReadiness(diorama_ticket) => (1, diorama_ticket),
                DioramaLoadStage::DioramaLoadDrain(diorama_ticket) => (10, diorama_ticket),
            };
            unsafe { *diorama_ticket_output = Box::into_raw(Box::new(diorama_ticket)) };
            diorama_code
        }
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_ticket_release(diorama_ticket: *mut DioramaLoadTicket) {
    if !diorama_ticket.is_null() {
        drop(unsafe { Box::from_raw(diorama_ticket) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_load_apply(
    conduct_session: *mut ConductSession,
    diorama_ticket: *mut DioramaLoadTicket,
    diorama_context: isize,
    diorama_sink: DioramaRestoreSink,
) {
    let conduct_session = unsafe { &mut *conduct_session };
    let diorama_ticket = unsafe { Box::from_raw(diorama_ticket) };
    let diorama_atelier = &mut conduct_session.conduct_atelier;
    let diorama_previous_list = QuireWorkbench.quire_titles_read(&diorama_atelier.atelier_quire);
    let diorama_summary = WorkbenchEntrance.diorama_load_apply(
        &mut diorama_atelier.diorama_session,
        &mut diorama_atelier.atelier_quire,
        &mut diorama_atelier.atelier_rack.atelier_sortie,
        &mut diorama_atelier.weir_session,
        &diorama_ticket,
    );
    if diorama_summary.diorama_restore_acceptance {
        for diorama_title in diorama_previous_list {
            AtelierEntrance
                .atelier_stall_release(diorama_atelier, diorama_title.quire_tab.quire_identity);
        }
        for diorama_title in &diorama_summary.diorama_restore_titles {
            AtelierEntrance.atelier_stall_add(
                diorama_atelier,
                diorama_title.quire_tab.quire_identity,
                diorama_title.quire_tab.quire_kind,
            );
        }
        for diorama_plan in &diorama_summary.diorama_restore_plans {
            WorkbenchEntrance.diorama_inspector_apply(
                diorama_plan,
                &mut diorama_atelier.atelier_rack.atelier_regimen,
                &mut diorama_atelier.atelier_rack.atelier_itinerary,
                diorama_atelier.salve_session.as_mut(),
                diorama_atelier.watchman_session.as_mut(),
                &mut diorama_atelier.covey_session,
            );
        }
        diorama_notice_send(conduct_session);
    }
    let diorama_reason = diorama_summary
        .diorama_restore_reason
        .as_deref()
        .unwrap_or("");
    let diorama_layout_list = layout::diorama_layout_build(&diorama_summary.diorama_restore_plans);
    let diorama_item = DioramaRestoreItem {
        diorama_layout_pointer: diorama_layout_list.as_ptr(),
        diorama_layout_count: diorama_layout_list.len(),
        diorama_restore_acceptance: u8::from(diorama_summary.diorama_restore_acceptance),
        diorama_restore_presence: u8::from(diorama_summary.diorama_restore_reason.is_some()),
        diorama_restore_reason: conduct_string_build(diorama_reason),
    };
    unsafe { diorama_sink(diorama_context, &diorama_item) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_scene_delete(
    conduct_session: *mut ConductSession,
    diorama_name: *const u16,
    diorama_name_length: usize,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let diorama_name = unsafe { conduct_wide_read(diorama_name, diorama_name_length) };
    match WorkbenchEntrance.diorama_scene_delete(
        &mut conduct_session.conduct_atelier.diorama_session,
        &diorama_name,
    ) {
        Ok(true) => 1,
        Ok(false) => 2,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_file_export(
    conduct_session: *const ConductSession,
    diorama_name: *const u16,
    diorama_name_length: usize,
    diorama_fallback: *const u16,
    diorama_fallback_length: usize,
    diorama_path: *const u16,
    diorama_path_length: usize,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let diorama_input = DioramaExportInput {
        diorama_name: unsafe { conduct_wide_read(diorama_name, diorama_name_length) },
        diorama_fallback: unsafe { conduct_wide_read(diorama_fallback, diorama_fallback_length) },
        diorama_path: unsafe { conduct_wide_read(diorama_path, diorama_path_length) },
    };
    match WorkbenchEntrance.diorama_file_export(
        &conduct_session.conduct_atelier.diorama_session,
        &diorama_input,
    ) {
        Ok(()) => 1,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diorama_file_import(
    conduct_session: *mut ConductSession,
    diorama_path: *const u16,
    diorama_path_length: usize,
    diorama_stem: *const u16,
    diorama_stem_length: usize,
    diorama_fallback: *const u16,
    diorama_fallback_length: usize,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let diorama_order = DioramaImportOrder {
        diorama_path: unsafe { conduct_wide_read(diorama_path, diorama_path_length) },
        diorama_stem: unsafe { conduct_wide_read(diorama_stem, diorama_stem_length) },
        diorama_fallback: unsafe { conduct_wide_read(diorama_fallback, diorama_fallback_length) },
    };
    match WorkbenchEntrance.diorama_file_import(
        &mut conduct_session.conduct_atelier.diorama_session,
        &diorama_order,
    ) {
        Ok(_) => 1,
        Err(diorama_refusal) => unsafe {
            diorama_refusal_send(diorama_refusal, diorama_detail_context, diorama_detail_sink)
        },
    }
}

unsafe fn diorama_refusal_send(
    diorama_refusal: DioramaRefusal,
    diorama_detail_context: isize,
    diorama_detail_sink: ConductStringSink,
) -> u8 {
    let (diorama_code, diorama_detail) = match diorama_refusal {
        DioramaRefusal::DioramaNameRefusal => (4, None),
        DioramaRefusal::DioramaUnreadableRefusal => (5, None),
        DioramaRefusal::DioramaInvalidRefusal => (6, None),
        DioramaRefusal::DioramaReadRefusal(diorama_detail) => (7, Some(diorama_detail)),
        DioramaRefusal::DioramaWriteRefusal(diorama_detail) => (8, Some(diorama_detail)),
    };
    if let Some(diorama_detail) = diorama_detail {
        unsafe {
            conduct_string_send(diorama_detail_context, diorama_detail_sink, &diorama_detail)
        };
    }
    diorama_code
}

unsafe fn diorama_snapshot_build(
    conduct_session: &ConductSession,
    diorama_pointer: *const DioramaLayoutItem,
    diorama_count: usize,
) -> DioramaSnapshot {
    let diorama_atelier = &conduct_session.conduct_atelier;
    let diorama_titles = QuireWorkbench.quire_titles_read(&diorama_atelier.atelier_quire);
    let diorama_tabs = diorama_titles
        .iter()
        .map(|diorama_title| {
            let diorama_id = diorama_title.quire_tab.quire_identity;
            let diorama_view = SortieWorkbench
                .sortie_view_read(&diorama_atelier.atelier_rack.atelier_sortie, diorama_id)
                .unwrap_or_default();
            let diorama_rules =
                WeirWorkbench.weir_rule_read(&diorama_atelier.weir_session, diorama_id);
            let diorama_inspector = WorkbenchEntrance.diorama_inspector_read(
                (diorama_id, diorama_title.quire_tab.quire_kind),
                &diorama_atelier.atelier_rack.atelier_regimen,
                &diorama_atelier.atelier_rack.atelier_itinerary,
                diorama_atelier.salve_session.as_ref(),
                diorama_atelier.watchman_session.as_ref(),
                &diorama_atelier.covey_session,
            );
            DioramaTabSnapshot {
                diorama_tab_id: diorama_id,
                diorama_tab_view: diorama_view,
                diorama_tab_rules: diorama_rules,
                diorama_tab_output: None,
                diorama_tab_inspector: diorama_inspector,
            }
        })
        .collect();
    DioramaSnapshot {
        diorama_layout_list: unsafe { conduct_slice_read(diorama_pointer, diorama_count) }
            .iter()
            .map(|diorama_item| unsafe {
                layout::diorama_layout_read(
                    diorama_item,
                    conduct_slice_read(
                        diorama_item.diorama_width_pointer,
                        diorama_item.diorama_width_count,
                    ),
                    conduct_slice_read(
                        diorama_item.diorama_fold_pointer,
                        diorama_item.diorama_fold_count,
                    ),
                )
            })
            .collect(),
        diorama_snapshot_titles: diorama_titles,
        diorama_snapshot_tabs: diorama_tabs,
    }
}

fn diorama_notice_send(conduct_session: &ConductSession) {
    if let Some(diorama_gate) = conduct_session.conduct_gate.as_deref() {
        let diorama_selection =
            QuireWorkbench.quire_selection_read(&conduct_session.conduct_atelier.atelier_quire);
        let _ = AtelierEntrance.atelier_gate_send(
            diorama_gate,
            AtelierNotice::AtelierNoticeTab(diorama_selection),
        );
    }
}
