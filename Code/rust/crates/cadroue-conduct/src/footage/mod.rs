pub mod contract;
mod convert;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::AtelierContract as _;
use cadroue_workbench::footage::FootageEntrance;
use cadroue_workbench::footage::contract::{FootageContract as _, FootageMedia, FootagePresence};
use cadroue_workbench::quire::QuireEntrance;
use cadroue_workbench::quire::contract::QuireContract as _;

use self::contract::{FootagePathSink, FootageTrackSink};
use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_string_send, conduct_wide_read};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn footage_entrance_open(
    conduct_session: *mut ConductSession,
    footage_unit: *const u16,
    footage_length: usize,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let footage_work = &mut conduct_session.conduct_atelier;
    let Some(footage_tab) = QuireEntrance.quire_selection_read(&footage_work.atelier_quire) else {
        return 0;
    };
    let footage_path = unsafe { conduct_wide_read(footage_unit, footage_length) };
    u8::from(AtelierEntrance.footage_source_open(footage_work, footage_tab, footage_path))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn footage_entrance_close(conduct_session: *mut ConductSession) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let footage_work = &mut conduct_session.conduct_atelier;
    let Some(footage_tab) = QuireEntrance.quire_selection_read(&footage_work.atelier_quire) else {
        return 0;
    };
    u8::from(AtelierEntrance.footage_source_close(
        footage_work,
        footage_tab,
        conduct_session.conduct_gate.as_deref(),
    ))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn footage_entrance_read(
    conduct_session: *const ConductSession,
    footage_context: isize,
    footage_sink: FootagePathSink,
    footage_output: *mut u64,
    footage_ticks: *mut i64,
) -> u8 {
    unsafe {
        *footage_output = 0;
        *footage_ticks = 0;
    }
    let footage_work = &unsafe { &*conduct_session }.conduct_atelier;
    let Some(footage_session) = QuireEntrance
        .quire_selection_read(&footage_work.atelier_quire)
        .and_then(|footage_tab| {
            AtelierEntrance.atelier_stall_read(&footage_work.atelier_rack, footage_tab)
        })
    else {
        return 0;
    };
    let footage_flag = u8::from(matches!(
        FootageEntrance.footage_media_read(footage_session),
        FootageMedia::FootageMediaFailure(_)
    )) << 1;
    let footage_opening = FootageEntrance.footage_opening_read(footage_session);
    unsafe { *footage_output = footage_opening.unwrap_or_default() };
    let Some((footage_path, footage_observation)) = footage_opening
        .and_then(|footage_opening| {
            FootageEntrance.footage_tab_read(footage_session, footage_opening)
        })
        .and_then(|footage_tab| footage_tab.footage_tab_facts.as_ref())
    else {
        return footage_flag;
    };
    let footage_duration = footage_observation
        .footage_observation_duration
        .unwrap_or_default();
    unsafe { *footage_ticks = (footage_duration / 100) as i64 };
    unsafe { conduct_string_send(footage_context, footage_sink, footage_path) };
    footage_flag
        | u8::from(
            footage_observation.footage_observation_audio
                == FootagePresence::FootagePresenceExistence,
        )
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn footage_track_read(
    conduct_session: *const ConductSession,
    footage_tab: *const [u8; 16],
    footage_context: isize,
    footage_sink: FootageTrackSink,
) -> u8 {
    let footage_work = &unsafe { &*conduct_session }.conduct_atelier;
    let footage_result = AtelierEntrance.atelier_track_read(footage_work, unsafe { *footage_tab });
    convert::footage_read_format(footage_result, footage_context, footage_sink)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn footage_track_set(
    conduct_session: *mut ConductSession,
    footage_tab: *const [u8; 16],
    footage_track_opening: u64,
    footage_track_index: u32,
    footage_track_selection: u8,
    footage_context: isize,
    footage_sink: FootageTrackSink,
) -> u8 {
    let footage_work = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let footage_result = AtelierEntrance.atelier_track_set(
        footage_work,
        unsafe { *footage_tab },
        footage_track_opening,
        footage_track_index,
        footage_track_selection != 0,
    );
    convert::footage_answer_format(footage_result, footage_context, footage_sink)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn footage_track_reset(
    conduct_session: *mut ConductSession,
    footage_tab: *const [u8; 16],
    footage_track_opening: u64,
    footage_context: isize,
    footage_sink: FootageTrackSink,
) -> u8 {
    let footage_work = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let footage_result = AtelierEntrance.atelier_track_reset(
        footage_work,
        unsafe { *footage_tab },
        footage_track_opening,
    );
    convert::footage_answer_format(footage_result, footage_context, footage_sink)
}
