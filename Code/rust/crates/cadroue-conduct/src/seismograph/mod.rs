pub mod contract;

use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::seismograph::SeismographEntrance as WorkbenchEntrance;
use cadroue_workbench::seismograph::contract::{
    SeismographContract as _, SeismographLane, SeismographStatus,
};

use crate::conduct::conduct_number_build;
use crate::conduct::contract::ConductSession;
use crate::seismograph::contract::{SeismographReadInput, SeismographReadSink};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn seismograph_read(
    conduct_session: *const ConductSession,
    seismograph_input: *const SeismographReadInput,
    conduct_context: isize,
    seismograph_sink: SeismographReadSink,
) -> u8 {
    let seismograph_input = unsafe { &*seismograph_input };
    let seismograph_origin = conduct_number_build(
        seismograph_input.seismograph_origin.seismograph_low_word,
        seismograph_input.seismograph_origin.seismograph_high_word,
    );
    let seismograph_limit = conduct_number_build(
        seismograph_input.seismograph_limit.seismograph_low_word,
        seismograph_input.seismograph_limit.seismograph_high_word,
    );
    if seismograph_origin > seismograph_limit || seismograph_input.seismograph_column_count == 0 {
        return 3;
    }
    let Some(seismograph_board) = unsafe { &*conduct_session }
        .conduct_atelier
        .seismograph_session
        .as_ref()
    else {
        return 2;
    };
    let seismograph_lane = match seismograph_input.seismograph_lane {
        0 => SeismographLane::SeismographSourceLane,
        1 => SeismographLane::SeismographTreatedLane,
        _ => return 3,
    };
    let seismograph_view = WorkbenchEntrance.seismograph_read(
        seismograph_board,
        seismograph_input.seismograph_tab,
        seismograph_lane,
        seismograph_origin,
        seismograph_limit,
        seismograph_input.seismograph_column_count,
    );
    let seismograph_status = match seismograph_view.seismograph_view_status {
        SeismographStatus::SeismographEmptyStatus => 0,
        SeismographStatus::SeismographLoadingStatus => 1,
        SeismographStatus::SeismographReadyStatus => 2,
        SeismographStatus::SeismographAbsentStatus => 3,
        SeismographStatus::SeismographUpdatingStatus => 4,
    };
    unsafe {
        seismograph_sink(
            conduct_context,
            seismograph_status,
            seismograph_view.seismograph_view_levels.as_ptr(),
            seismograph_view.seismograph_view_levels.len(),
        );
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn seismograph_toggle_read(
    conduct_session: *const ConductSession,
    seismograph_tab: *const [u8; 16],
) -> u8 {
    let seismograph_state = unsafe { &*conduct_session }
        .conduct_atelier
        .seismograph_session
        .as_ref()
        .and_then(|seismograph_board| {
            WorkbenchEntrance
                .seismograph_toggle_read(seismograph_board, unsafe { *seismograph_tab })
        });
    match seismograph_state {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn seismograph_toggle_set(
    conduct_session: *mut ConductSession,
    seismograph_tab: *const [u8; 16],
    seismograph_flag: u8,
) -> u8 {
    let Some(seismograph_board) = unsafe { &mut *conduct_session }
        .conduct_atelier
        .seismograph_session
        .as_mut()
    else {
        return 2;
    };
    WorkbenchEntrance.seismograph_toggle_set(
        seismograph_board,
        unsafe { *seismograph_tab },
        seismograph_flag != 0,
    );
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn seismograph_start(
    conduct_session: *mut ConductSession,
    seismograph_tab: *const [u8; 16],
    seismograph_lane: u8,
) -> u8 {
    let seismograph_lane = match seismograph_lane {
        0 => SeismographLane::SeismographSourceLane,
        1 => SeismographLane::SeismographTreatedLane,
        _ => return 3,
    };
    let conduct_session = unsafe { &mut *conduct_session };
    let seismograph_gate = conduct_session.conduct_gate.as_deref();
    if AtelierEntrance.seismograph_start(
        &mut conduct_session.conduct_atelier,
        unsafe { *seismograph_tab },
        seismograph_lane,
        seismograph_gate,
    ) {
        1
    } else {
        2
    }
}
