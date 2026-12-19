pub mod contract;
mod convert;

use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::roundsman::RoundsmanEntrance as WorkbenchEntrance;
use cadroue_workbench::roundsman::contract::RoundsmanContract as _;

use crate::conduct::conduct_wide_read;
use crate::conduct::contract::ConductSession;
use crate::roundsman::contract::RoundsmanReadingSink;
use crate::roundsman::convert::{roundsman_denial_convert, roundsman_reading_send};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn roundsman_read(
    conduct_session: *const ConductSession,
    conduct_context: isize,
    roundsman_sink: RoundsmanReadingSink,
) -> u8 {
    let Some(roundsman_board) = unsafe { &*conduct_session }
        .conduct_atelier
        .atelier_roundsman
        .as_ref()
    else {
        return 4;
    };
    let roundsman_reading = WorkbenchEntrance.roundsman_read(roundsman_board);
    unsafe { roundsman_reading_send(roundsman_reading, conduct_context, roundsman_sink) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn roundsman_open(
    conduct_session: *mut ConductSession,
    roundsman_unit: *const u16,
    roundsman_length: usize,
    conduct_context: isize,
    roundsman_sink: RoundsmanReadingSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let roundsman_folder = unsafe { conduct_wide_read(roundsman_unit, roundsman_length) };
    match AtelierEntrance.roundsman_open(&mut conduct_session.conduct_atelier, &roundsman_folder) {
        Ok(roundsman_reading) => unsafe {
            roundsman_reading_send(roundsman_reading, conduct_context, roundsman_sink)
        },
        Err(roundsman_denial) => roundsman_denial_convert(roundsman_denial),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn roundsman_entrance_check(
    conduct_session: *mut ConductSession,
    roundsman_unit: *const u16,
    roundsman_length: usize,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let roundsman_folder = unsafe { conduct_wide_read(roundsman_unit, roundsman_length) };
    match AtelierEntrance.roundsman_check(
        &mut conduct_session.conduct_atelier,
        &roundsman_folder,
        conduct_session.conduct_gate.as_deref(),
    ) {
        Ok(()) => 1,
        Err(roundsman_denial) => roundsman_denial_convert(roundsman_denial),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn roundsman_entrance_cancel(
    conduct_session: *mut ConductSession,
) -> u8 {
    let Some(roundsman_board) = unsafe { &mut *conduct_session }
        .conduct_atelier
        .atelier_roundsman
        .as_mut()
    else {
        return 4;
    };
    WorkbenchEntrance.roundsman_cancel(roundsman_board);
    1
}
