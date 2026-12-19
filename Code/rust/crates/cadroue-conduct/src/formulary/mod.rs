pub mod contract;
mod convert;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::AtelierContract as _;
use cadroue_workbench::formulary::FormularyEntrance as WorkbenchEntrance;
use cadroue_workbench::formulary::contract::{
    FormularyContract as _, FormularyGesture, FormularyPlacement, FormularyReason,
    FormularyRefusal, FormularySession, FormularyTarget, FormularyVerdict,
};

use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{conduct_slice_read, conduct_string_send, conduct_wide_read};
use crate::formulary::contract::{FormularyInput, FormularyViewSink};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn formulary_gate_run(
    conduct_session: *mut ConductSession,
    formulary_input: *const FormularyInput,
    conduct_context: isize,
    conduct_sink: ConductStringSink,
) -> u8 {
    let formulary_result = unsafe { formulary_input_run(&mut *conduct_session, &*formulary_input) };
    let (formulary_code, formulary_detail) = convert::formulary_reply_format(&formulary_result);
    if let Some(formulary_detail) = formulary_detail {
        unsafe { conduct_string_send(conduct_context, conduct_sink, formulary_detail) };
    }
    formulary_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn formulary_tab_read(
    conduct_session: *const ConductSession,
    formulary_tab: *const [u8; 16],
    conduct_context: isize,
    formulary_sink: FormularyViewSink,
) {
    let formulary_result = WorkbenchEntrance
        .formulary_catalogue_read(formulary_state_read(unsafe { &*conduct_session }), unsafe {
            *formulary_tab
        });
    unsafe { convert::formulary_view_send(&formulary_result, conduct_context, formulary_sink) };
}

unsafe fn formulary_input_run(
    conduct_session: &mut ConductSession,
    formulary_input: &FormularyInput,
) -> Result<FormularyVerdict, FormularyRefusal> {
    let formulary_tab = unsafe { *formulary_input.formulary_tab };
    let formulary_target = formulary_input.formulary_target;
    match formulary_input.formulary_kind {
        0 => WorkbenchEntrance.formulary_tab_select(
            formulary_state_seek(conduct_session),
            formulary_tab,
            FormularyTarget::FormularyTargetIdentifier(formulary_target),
        ),
        1 => WorkbenchEntrance
            .formulary_preset_create(formulary_state_seek(conduct_session), formulary_tab),
        2 => WorkbenchEntrance.formulary_preset_delete(
            formulary_state_seek(conduct_session),
            formulary_tab,
            FormularyTarget::FormularyTargetIdentifier(formulary_target),
        ),
        3 => {
            let formulary_gesture = match formulary_input.formulary_gesture {
                0 => FormularyGesture::FormularyResetGesture,
                1 => FormularyGesture::FormularySaveGesture,
                _ => {
                    return Ok(FormularyVerdict::FormularyRejection(
                        FormularyReason::FormularyReasonOrder,
                    ));
                }
            };
            WorkbenchEntrance.formulary_card_apply(
                formulary_state_seek(conduct_session),
                formulary_tab,
                formulary_target,
                formulary_gesture,
            )
        }
        4 => {
            let formulary_label = unsafe {
                conduct_wide_read(
                    formulary_input.formulary_payload,
                    formulary_input.formulary_payload_length,
                )
            };
            WorkbenchEntrance.formulary_preset_update(
                formulary_state_seek(conduct_session),
                formulary_tab,
                FormularyTarget::FormularyTargetIdentifier(formulary_target),
                &formulary_label,
            )
        }
        5 => {
            let formulary_path = unsafe {
                conduct_wide_read(
                    formulary_input.formulary_payload,
                    formulary_input.formulary_payload_length,
                )
            };
            WorkbenchEntrance.formulary_preset_export(
                formulary_state_read(conduct_session),
                formulary_tab,
                formulary_target,
                &formulary_path,
            )
        }
        6 => {
            let formulary_path = unsafe {
                conduct_wide_read(
                    formulary_input.formulary_payload,
                    formulary_input.formulary_payload_length,
                )
            };
            WorkbenchEntrance.formulary_preset_import(
                formulary_state_seek(conduct_session),
                formulary_tab,
                &formulary_path,
            )
        }
        7 => {
            let formulary_order = unsafe {
                conduct_slice_read(
                    formulary_input.formulary_order,
                    formulary_input.formulary_order_length,
                )
            };
            WorkbenchEntrance.formulary_order_move(
                formulary_state_seek(conduct_session),
                formulary_tab,
                FormularyTarget::FormularyTargetIdentifier(formulary_target),
                FormularyPlacement::FormularyAbsolutePlacement(formulary_input.formulary_position),
                formulary_order,
            )
        }
        8 => {
            let formulary_eligibility = unsafe {
                conduct_slice_read(
                    formulary_input.formulary_eligibility,
                    formulary_input.formulary_eligibility_length,
                )
            };
            let formulary_order = unsafe {
                conduct_slice_read(
                    formulary_input.formulary_order,
                    formulary_input.formulary_order_length,
                )
            };
            WorkbenchEntrance.formulary_order_move(
                formulary_state_seek(conduct_session),
                formulary_tab,
                FormularyTarget::FormularyTargetIdentifier(formulary_target),
                FormularyPlacement::FormularyRelativePlacement(
                    formulary_input.formulary_direction,
                    formulary_eligibility,
                ),
                formulary_order,
            )
        }
        _ => Ok(FormularyVerdict::FormularyRejection(
            FormularyReason::FormularyReasonOrder,
        )),
    }
}

fn formulary_state_read(conduct_session: &ConductSession) -> &FormularySession {
    AtelierEntrance
        .atelier_hold_read(&conduct_session.conduct_atelier.atelier_rack.formulary_hold)
        .0
}

fn formulary_state_seek(conduct_session: &mut ConductSession) -> &mut FormularySession {
    AtelierEntrance
        .atelier_hold_seek(&mut conduct_session.conduct_atelier.atelier_rack.formulary_hold)
        .0
}
