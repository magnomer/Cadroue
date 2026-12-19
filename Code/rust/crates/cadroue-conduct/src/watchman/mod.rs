pub mod contract;
mod convert;

use cadroue_workbench::watchman::WatchmanEntrance as Workbench;
use cadroue_workbench::watchman::contract::{WatchmanContract as _, WatchmanEdit, WatchmanReply};

use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{conduct_string_send, conduct_wide_read};
use crate::watchman::contract::{WatchmanInput, WatchmanViewSink};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn watchman_gate_run(
    conduct_session: *mut ConductSession,
    watchman_input: *const WatchmanInput,
    conduct_context: isize,
    conduct_sink: ConductStringSink,
) -> u8 {
    let watchman_reply = unsafe { watchman_input_run(&mut *conduct_session, &*watchman_input) };
    let (watchman_code, watchman_reason) = convert::watchman_reply_format(watchman_reply);
    if let Some(watchman_reason) = watchman_reason {
        unsafe { conduct_string_send(conduct_context, conduct_sink, &watchman_reason) };
    }
    watchman_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn watchman_read(
    conduct_session: *const ConductSession,
    watchman_tab: *const [u8; 16],
    watchman_stage: *const u16,
    watchman_stage_length: usize,
    conduct_context: isize,
    watchman_sink: WatchmanViewSink,
) {
    let watchman_view = unsafe { &*conduct_session }
        .conduct_atelier
        .watchman_session
        .as_ref()
        .and_then(|watchman_board| {
            let watchman_stage =
                unsafe { conduct_wide_read(watchman_stage, watchman_stage_length) };
            Workbench.watchman_read(watchman_board, unsafe { *watchman_tab }, &watchman_stage)
        });
    unsafe { convert::watchman_view_send(watchman_view.as_ref(), conduct_context, watchman_sink) };
}

unsafe fn watchman_input_run(
    conduct_session: &mut ConductSession,
    watchman_input: &WatchmanInput,
) -> WatchmanReply {
    let Some(watchman_board) = conduct_session.conduct_atelier.watchman_session.as_mut() else {
        return WatchmanReply::WatchmanRejection;
    };
    let watchman_tab = unsafe { *watchman_input.watchman_tab };
    let watchman_flag = watchman_input.watchman_flag != 0;
    let [watchman_value, ..] = watchman_input.watchman_values;
    match watchman_input.watchman_kind {
        0 => {
            let watchman_stage = unsafe {
                conduct_wide_read(
                    watchman_input.watchman_stage,
                    watchman_input.watchman_stage_length,
                )
            };
            Workbench.watchman_edit_apply(
                watchman_board,
                watchman_tab,
                &watchman_stage,
                WatchmanEdit::WatchmanEditActivation(watchman_flag),
            )
        }
        1 => Workbench.watchman_persist(watchman_board, watchman_tab, watchman_flag),
        2 => {
            let watchman_stage = unsafe {
                conduct_wide_read(
                    watchman_input.watchman_stage,
                    watchman_input.watchman_stage_length,
                )
            };
            let watchman_slot = unsafe {
                conduct_wide_read(
                    watchman_input.watchman_slot,
                    watchman_input.watchman_slot_length,
                )
            };
            Workbench.watchman_edit_apply(
                watchman_board,
                watchman_tab,
                &watchman_stage,
                WatchmanEdit::WatchmanEditValue(
                    &watchman_slot,
                    watchman_flag.then_some(watchman_value),
                ),
            )
        }
        3 | 4 => {
            let watchman_stage = unsafe {
                conduct_wide_read(
                    watchman_input.watchman_stage,
                    watchman_input.watchman_stage_length,
                )
            };
            let watchman_slot = unsafe {
                conduct_wide_read(
                    watchman_input.watchman_slot,
                    watchman_input.watchman_slot_length,
                )
            };
            let watchman_payload = unsafe {
                conduct_wide_read(
                    watchman_input.watchman_payload,
                    watchman_input.watchman_payload_length,
                )
            };
            let watchman_edit = if watchman_input.watchman_kind == 3 {
                WatchmanEdit::WatchmanEditPayload(&watchman_slot, &watchman_payload)
            } else {
                WatchmanEdit::WatchmanEditOption(&watchman_slot, &watchman_payload)
            };
            Workbench.watchman_edit_apply(
                watchman_board,
                watchman_tab,
                &watchman_stage,
                watchman_edit,
            )
        }
        5 => Workbench.watchman_edit_apply(
            watchman_board,
            watchman_tab,
            "blank",
            WatchmanEdit::WatchmanEditColor(watchman_input.watchman_values),
        ),
        6 => Workbench.watchman_toggle(watchman_board, watchman_tab),
        _ => WatchmanReply::WatchmanRejection,
    }
}
