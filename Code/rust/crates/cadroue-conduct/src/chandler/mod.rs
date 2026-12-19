pub mod contract;

use cadroue_workbench::chandler::ChandlerEntrance as WorkbenchEntrance;
use cadroue_workbench::chandler::contract::{
    ChandlerContract as _, ChandlerMode, ChandlerRefusal, ChandlerStatus,
};

use crate::chandler::contract::{ChandlerStatusItem, ChandlerStatusSink};
use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{conduct_option_read, conduct_string_build, conduct_string_send};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn chandler_status_read(
    conduct_session: *const ConductSession,
    chandler_mode: u8,
    chandler_context: isize,
    chandler_sink: ChandlerStatusSink,
) {
    let Some(chandler_mode) = chandler_mode_parse(chandler_mode) else {
        return;
    };
    let conduct_session = unsafe { &*conduct_session };
    if let Ok(chandler_status) = WorkbenchEntrance.chandler_status_read(
        &conduct_session.conduct_atelier.atelier_chandler,
        chandler_mode,
    ) {
        unsafe {
            chandler_status_send(&chandler_status, chandler_context, chandler_sink);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn chandler_folder_prepare(
    conduct_session: *const ConductSession,
    chandler_mode: u8,
    chandler_result_context: isize,
    chandler_result_sink: ConductStringSink,
    chandler_detail_context: isize,
    chandler_detail_sink: ConductStringSink,
) -> u8 {
    let Some(chandler_mode) = chandler_mode_parse(chandler_mode) else {
        return 9;
    };
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance.chandler_folder_prepare(
        &conduct_session.conduct_atelier.atelier_chandler,
        chandler_mode,
    ) {
        Ok(chandler_folder) => {
            unsafe {
                conduct_string_send(
                    chandler_result_context,
                    chandler_result_sink,
                    &chandler_folder,
                );
            }
            1
        }
        Err(chandler_refusal) => unsafe {
            chandler_refusal_send(
                chandler_refusal,
                chandler_detail_context,
                chandler_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn chandler_install_start(
    conduct_session: *mut ConductSession,
    chandler_mode: u8,
    chandler_detail_context: isize,
    chandler_detail_sink: ConductStringSink,
) -> u8 {
    let Some(chandler_mode) = chandler_mode_parse(chandler_mode) else {
        return 9;
    };
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance.chandler_install_start(
        &mut conduct_session.conduct_atelier.atelier_chandler,
        chandler_mode,
    ) {
        Ok(()) => 1,
        Err(chandler_refusal) => unsafe {
            chandler_refusal_send(
                chandler_refusal,
                chandler_detail_context,
                chandler_detail_sink,
            )
        },
    }
}

fn chandler_mode_parse(chandler_mode: u8) -> Option<ChandlerMode> {
    match chandler_mode {
        0 => Some(ChandlerMode::ChandlerFlyleafMode),
        1 => Some(ChandlerMode::ChandlerSystemMode),
        _ => None,
    }
}

unsafe fn chandler_status_send(
    chandler_status: &ChandlerStatus,
    chandler_context: isize,
    chandler_sink: ChandlerStatusSink,
) {
    let chandler_library = chandler_status
        .chandler_library_folder
        .as_deref()
        .map(conduct_string_build);
    let chandler_item = ChandlerStatusItem {
        chandler_installed_flag: u8::from(chandler_status.chandler_installed_flag),
        chandler_running_flag: u8::from(chandler_status.chandler_running_flag),
        chandler_ratio: chandler_status.chandler_ratio,
        chandler_library_folder: conduct_option_read(chandler_library),
    };
    unsafe { chandler_sink(chandler_context, &chandler_item) };
}

unsafe fn chandler_refusal_send(
    chandler_refusal: ChandlerRefusal,
    chandler_detail_context: isize,
    chandler_detail_sink: ConductStringSink,
) -> u8 {
    let (chandler_code, chandler_detail) = chandler_refusal_read(&chandler_refusal);
    if !chandler_detail.is_empty() {
        unsafe {
            conduct_string_send(
                chandler_detail_context,
                chandler_detail_sink,
                chandler_detail,
            );
        }
    }
    chandler_code
}

fn chandler_refusal_read(chandler_refusal: &ChandlerRefusal) -> (u8, &str) {
    match chandler_refusal {
        ChandlerRefusal::ChandlerReasonDependency(chandler_detail) => (2, chandler_detail),
        ChandlerRefusal::ChandlerReasonTransfer(chandler_detail) => (3, chandler_detail),
        ChandlerRefusal::ChandlerReasonAsset(chandler_detail) => (4, chandler_detail),
        ChandlerRefusal::ChandlerReasonShader(chandler_detail) => (5, chandler_detail),
        ChandlerRefusal::ChandlerReasonLibrary(chandler_detail) => (6, chandler_detail),
        ChandlerRefusal::ChandlerReasonOccupancy(chandler_detail) => (7, chandler_detail),
        ChandlerRefusal::ChandlerReasonCancellation => (8, ""),
    }
}
