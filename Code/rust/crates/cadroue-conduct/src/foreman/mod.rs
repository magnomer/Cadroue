pub mod contract;
mod convert;

use alloc::string::String;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::{AtelierContract as _, AtelierNotice};
use cadroue_workbench::foreman::ForemanEntrance as Workbench;
use cadroue_workbench::foreman::contract::{
    ForemanAction::{
        ForemanCancelAction, ForemanPauseAction, ForemanSetAction, ForemanSharingAction,
        ForemanStartAction, ForemanStopAction,
    },
    ForemanContract as _, ForemanFailure, ForemanVerdict,
};
use cadroue_workbench::roster::RosterEntrance as Roster;
use cadroue_workbench::roster::contract::RosterContract as _;

use crate::conduct::conduct_string_send;
use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::foreman::contract::{ForemanGateInput, ForemanGateReply, ForemanStatusSink};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn foreman_gate_run(
    conduct_session: *mut ConductSession,
    foreman_input: *const ForemanGateInput,
    foreman_reply: *mut ForemanGateReply,
    conduct_context: isize,
    conduct_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let foreman_input = unsafe { &*foreman_input };
    let foreman_atelier = &mut conduct_session.conduct_atelier;
    let foreman_flag = foreman_input.foreman_flag != 0;
    let foreman_target = foreman_input.foreman_target;
    let foreman_item = foreman_input.foreman_item;
    let foreman_verdict = match foreman_input.foreman_order {
        0 => Workbench.foreman_control_apply(
            &mut foreman_atelier.atelier_foreman,
            foreman_target,
            ForemanStartAction,
        ),
        1 => Workbench.foreman_control_apply(
            &mut foreman_atelier.atelier_foreman,
            foreman_target,
            ForemanPauseAction,
        ),
        2 => Workbench.foreman_control_apply(
            &mut foreman_atelier.atelier_foreman,
            foreman_target,
            ForemanStopAction,
        ),
        3 => Workbench.foreman_control_apply(
            &mut foreman_atelier.atelier_foreman,
            foreman_target,
            ForemanCancelAction {
                foreman_action_stamp: foreman_flag.then_some(foreman_input.foreman_stamp),
            },
        ),
        4 => Roster.roster_board_clear(
            &mut foreman_atelier.atelier_foreman,
            &mut foreman_atelier.headcount_rack,
            foreman_target,
            foreman_flag,
        ),
        5 => Roster.roster_done_clear(
            &mut foreman_atelier.atelier_foreman,
            &mut foreman_atelier.headcount_rack,
            foreman_target,
            foreman_flag,
        ),
        6 => Roster.roster_selection_remove(
            &mut foreman_atelier.atelier_foreman,
            &mut foreman_atelier.headcount_rack,
            foreman_target,
        ),
        7 => Roster.roster_batch_remove(
            &mut foreman_atelier.atelier_foreman,
            &mut foreman_atelier.headcount_rack,
            foreman_target,
            foreman_item,
            foreman_flag,
        ),
        8 => Workbench.foreman_control_apply(
            &mut foreman_atelier.atelier_foreman,
            [0u8; 16],
            ForemanSharingAction {
                foreman_action_flag: foreman_flag,
            },
        ),
        9 => Workbench.foreman_control_apply(
            &mut foreman_atelier.atelier_foreman,
            foreman_target,
            ForemanSetAction {
                foreman_action_flag: foreman_flag,
            },
        ),
        10 => Roster.roster_work_reset(
            &mut foreman_atelier.atelier_foreman,
            &mut foreman_atelier.headcount_rack,
            foreman_target,
            foreman_item,
        ),
        11 => Roster.roster_work_cancel(
            &mut foreman_atelier.atelier_foreman,
            &mut foreman_atelier.headcount_rack,
            foreman_target,
            foreman_item,
        ),
        _ => ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureHost(String::from(
            "Unknown foreman order.",
        ))),
    };
    if let Some(foreman_gate) = conduct_session.conduct_gate.as_deref()
        && Workbench.foreman_notices_remove(&mut foreman_atelier.atelier_foreman)
    {
        let _ = AtelierEntrance.atelier_gate_send(foreman_gate, AtelierNotice::ForemanWakeNotice);
    }
    let (foreman_code, foreman_answer, foreman_detail) =
        convert::foreman_reply_build(&foreman_verdict);
    unsafe { *foreman_reply = foreman_answer };
    if let Some(foreman_detail) = foreman_detail {
        unsafe { conduct_string_send(conduct_context, conduct_sink, foreman_detail) };
    }
    foreman_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn foreman_status_read(
    conduct_session: *const ConductSession,
    foreman_station: *const [u8; 16],
    conduct_context: isize,
    foreman_sink: ForemanStatusSink,
) {
    let foreman_atelier = &unsafe { &*conduct_session }.conduct_atelier;
    let foreman_overview = Roster.roster_overview_read(
        &foreman_atelier.atelier_foreman,
        &foreman_atelier.headcount_rack,
        &foreman_atelier.atelier_quire,
        unsafe { *foreman_station },
    );
    match foreman_overview.as_ref() {
        Some(foreman_overview) => {
            let foreman_snapshots = convert::foreman_snapshot_build(foreman_overview);
            let foreman_status =
                convert::foreman_status_build(foreman_overview, &foreman_snapshots);
            unsafe { foreman_sink(conduct_context, &foreman_status) };
        }
        None => {
            let foreman_status = convert::foreman_status_create();
            unsafe { foreman_sink(conduct_context, &foreman_status) };
        }
    }
}
