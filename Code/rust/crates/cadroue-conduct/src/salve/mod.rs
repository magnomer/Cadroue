pub mod contract;
mod convert;

use alloc::string::String;

use cadroue_workbench::atelier::contract::AtelierNotice;
use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::quire::{QuireEntrance, contract::QuireContract as _};
use cadroue_workbench::salve::{
    SalveEntrance as WorkbenchEntrance,
    contract::{SalveContract as _, SalveRefusal, SalveSession as WorkbenchSession},
};

use crate::conduct::{
    conduct_string_send, conduct_wide_read,
    contract::{ConductSession, ConductStringSink},
};
use crate::salve::contract::SalveReadSink;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn salve_gate_run(
    conduct_session: *mut ConductSession,
    salve_tab: *const [u8; 16],
    salve_action: u8,
    salve_opening_flag: u8,
    salve_opening: u64,
    conduct_context: isize,
    conduct_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let salve_tab = unsafe { *salve_tab };
    let salve_opening = (salve_opening_flag != 0).then_some(salve_opening);
    let salve_result =
        salve_board_seek(conduct_session, salve_tab, salve_opening).and_then(|salve_board| {
            match salve_action {
                0 => WorkbenchEntrance.salve_run(salve_board, salve_tab),
                _ => {
                    let _ = WorkbenchEntrance.salve_cancel(salve_board, salve_tab);
                    Ok(None)
                }
            }
        });
    let (salve_code, salve_detail) = match salve_action {
        0 => convert::salve_run_convert(&salve_result),
        _ => match &salve_result {
            Ok(_) => (1, None),
            Err(salve_refusal) => convert::salve_refusal_convert(salve_refusal),
        },
    };
    if let Some(salve_detail) = salve_detail {
        unsafe { conduct_string_send(conduct_context, conduct_sink, salve_detail) };
    }
    salve_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn salve_edit_commit(
    conduct_session: *mut ConductSession,
    salve_tab: *const [u8; 16],
    salve_opening_flag: u8,
    salve_opening: u64,
    salve_edit_kind: u8,
    salve_kind_units: *const u16,
    salve_kind_length: usize,
    salve_value: u8,
    conduct_context: isize,
    conduct_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let salve_tab = unsafe { *salve_tab };
    let salve_opening = (salve_opening_flag != 0).then_some(salve_opening);
    let salve_kind_name = if salve_edit_kind <= 1 {
        unsafe { conduct_wide_read(salve_kind_units, salve_kind_length) }
    } else {
        String::new()
    };
    let salve_edit_order = convert::salve_edit_read(salve_edit_kind, &salve_kind_name, salve_value);
    let salve_result =
        salve_board_seek(conduct_session, salve_tab, salve_opening).and_then(|salve_board| {
            WorkbenchEntrance.salve_edit_commit(salve_board, salve_tab, salve_edit_order)
        });
    if let (Ok(salve_reply), Some(atelier_gate)) =
        (&salve_result, conduct_session.conduct_gate.as_deref())
    {
        let _ = AtelierEntrance.atelier_gate_send(
            atelier_gate,
            AtelierNotice::SalveWakeNotice(salve_reply.salve_edit_notice),
        );
    }
    let (salve_edit_code, salve_detail) = convert::salve_edit_convert(&salve_result);
    if let Some(salve_detail) = salve_detail {
        unsafe { conduct_string_send(conduct_context, conduct_sink, salve_detail) };
    }
    salve_edit_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn salve_read(
    conduct_session: *const ConductSession,
    salve_tab: *const [u8; 16],
    salve_stage_units: *const u16,
    salve_stage_length: usize,
    salve_opening_flag: u8,
    salve_opening: u64,
    conduct_context: isize,
    salve_sink: SalveReadSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let salve_tab = unsafe { *salve_tab };
    let salve_stage = unsafe { conduct_wide_read(salve_stage_units, salve_stage_length) };
    let salve_opening = (salve_opening_flag != 0).then_some(salve_opening);
    let salve_result =
        salve_guard_check(conduct_session, salve_tab, salve_opening).and_then(|()| {
            let salve_board = conduct_session
                .conduct_atelier
                .salve_session
                .as_ref()
                .ok_or(SalveRefusal::SalveRefusalAbsence)?;
            WorkbenchEntrance.salve_read(salve_board, salve_tab, &salve_stage)
        });
    unsafe { convert::salve_read_send(&salve_result, conduct_context, salve_sink) };
}

fn salve_guard_check(
    conduct_session: &ConductSession,
    salve_tab: [u8; 16],
    salve_opening: Option<u64>,
) -> Result<(), SalveRefusal> {
    let atelier_session = &conduct_session.conduct_atelier;
    let salve_tab_kind = QuireEntrance.quire_kind_read(&atelier_session.atelier_quire, salve_tab);
    let salve_rack_opening = salve_opening.and_then(|_| {
        AtelierEntrance.atelier_opening_read(&atelier_session.atelier_rack, salve_tab)
    });
    WorkbenchEntrance.salve_guard_check(salve_tab_kind, salve_opening, salve_rack_opening)
}

fn salve_board_seek(
    conduct_session: &mut ConductSession,
    salve_tab: [u8; 16],
    salve_opening: Option<u64>,
) -> Result<&mut WorkbenchSession, SalveRefusal> {
    salve_guard_check(conduct_session, salve_tab, salve_opening)?;
    conduct_session
        .conduct_atelier
        .salve_session
        .as_mut()
        .ok_or(SalveRefusal::SalveRefusalAbsence)
}
