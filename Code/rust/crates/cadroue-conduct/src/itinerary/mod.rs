pub mod contract;
mod gate;
mod option;
mod order;

use alloc::{string::String, vec::Vec};

use cadroue_workbench::itinerary::ItineraryEntrance as WorkbenchEntrance;
use cadroue_workbench::itinerary::contract::{
    ItineraryAudioStage, ItineraryContract as _, ItinerarySection, ItinerarySession,
};

use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_string_send, conduct_wide_read};
use crate::itinerary::contract::ItinerarySink;
use crate::itinerary::gate::{itinerary_field_set, itinerary_value_read};
use crate::itinerary::order::{
    itinerary_direction_move, itinerary_key_read, itinerary_reply_read, itinerary_section_read,
    itinerary_stage_read,
};

fn itinerary_board_read(conduct_session: &ConductSession) -> &ItinerarySession {
    &conduct_session
        .conduct_atelier
        .atelier_rack
        .atelier_itinerary
}

fn itinerary_board_seek(conduct_session: &mut ConductSession) -> &mut ItinerarySession {
    &mut conduct_session
        .conduct_atelier
        .atelier_rack
        .atelier_itinerary
}

unsafe fn itinerary_paths_read(
    itinerary_path: *const u16,
    itinerary_path_length: usize,
) -> Vec<String> {
    unsafe { conduct_wide_read(itinerary_path, itinerary_path_length) }
        .split_terminator('\0')
        .map(String::from)
        .collect()
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn itinerary_order_read(
    conduct_session: *const ConductSession,
    itinerary_tab: *const [u8; 16],
    itinerary_context: isize,
    itinerary_sink: ItinerarySink,
    itinerary_output: *mut u8,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let Some(itinerary_view) = WorkbenchEntrance
        .itinerary_snapshot_read(itinerary_board_read(conduct_session), unsafe {
            *itinerary_tab
        })
    else {
        return 3;
    };
    let mut itinerary_mask = u8::from(itinerary_view.itinerary_audio_plan.itinerary_audio_skip)
        << 6
        | (u8::from(itinerary_view.itinerary_audio_guard) << 7);
    for (itinerary_index, itinerary_stage) in itinerary_view
        .itinerary_audio_plan
        .itinerary_audio_stage
        .iter()
        .enumerate()
    {
        if itinerary_stage.itinerary_stage_activity {
            itinerary_mask |= 1u8 << itinerary_index;
        }
        let itinerary_key = itinerary_key_read(itinerary_stage_read(itinerary_stage));
        unsafe { conduct_string_send(itinerary_context, itinerary_sink, itinerary_key) };
    }
    unsafe { *itinerary_output = itinerary_mask };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn itinerary_order_move(
    conduct_session: *mut ConductSession,
    itinerary_tab: *const [u8; 16],
    itinerary_name: *const u16,
    itinerary_stage_length: usize,
    itinerary_direction: i32,
    itinerary_path: *const u16,
    itinerary_path_length: usize,
) -> u8 {
    let itinerary_board = itinerary_board_seek(unsafe { &mut *conduct_session });
    let itinerary_tab = unsafe { *itinerary_tab };
    let itinerary_name = unsafe { conduct_wide_read(itinerary_name, itinerary_stage_length) };
    let itinerary_list = unsafe { itinerary_paths_read(itinerary_path, itinerary_path_length) };
    let Some(ItinerarySection::ItinerarySectionStage(itinerary_kind)) =
        itinerary_section_read(&itinerary_name)
    else {
        return 4;
    };
    let Some(itinerary_plan) =
        WorkbenchEntrance.itinerary_audio_read(itinerary_board, itinerary_tab)
    else {
        return 3;
    };
    match itinerary_direction_move(&itinerary_plan, itinerary_kind, itinerary_direction) {
        Ok(itinerary_order) => itinerary_reply_read(WorkbenchEntrance.itinerary_order_set(
            itinerary_board,
            &itinerary_list,
            itinerary_tab,
            &itinerary_order,
        )),
        Err(itinerary_code) => itinerary_code,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn itinerary_view_read(
    conduct_session: *const ConductSession,
    itinerary_tab: *const [u8; 16],
    itinerary_name: *const u16,
    itinerary_stage_length: usize,
    itinerary_context: isize,
    itinerary_sink: ItinerarySink,
    itinerary_output: *mut u8,
) -> u8 {
    let itinerary_board = itinerary_board_read(unsafe { &*conduct_session });
    let itinerary_tab = unsafe { *itinerary_tab };
    let itinerary_name = unsafe { conduct_wide_read(itinerary_name, itinerary_stage_length) };
    let Some(itinerary_section) = itinerary_section_read(&itinerary_name) else {
        return 4;
    };
    let Some(itinerary_view) =
        WorkbenchEntrance.itinerary_snapshot_read(itinerary_board, itinerary_tab)
    else {
        return 3;
    };
    let itinerary_retention =
        WorkbenchEntrance.itinerary_retention_read(itinerary_board, itinerary_tab);
    let (itinerary_activity, itinerary_persistence, itinerary_list) = match itinerary_section {
        ItinerarySection::ItinerarySectionSkip => (
            itinerary_view.itinerary_audio_plan.itinerary_audio_skip,
            itinerary_retention.itinerary_retention_skip.is_some(),
            Vec::new(),
        ),
        ItinerarySection::ItinerarySectionStage(itinerary_kind) => {
            let Some(itinerary_stage) = itinerary_view
                .itinerary_audio_plan
                .itinerary_audio_stage
                .iter()
                .find(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind)
            else {
                return 3;
            };
            (
                itinerary_stage.itinerary_stage_activity,
                itinerary_retention
                    .itinerary_retention_stage
                    .iter()
                    .any(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind),
                itinerary_value_read(itinerary_stage),
            )
        }
    };
    unsafe {
        *itinerary_output = u8::from(itinerary_activity)
            | (u8::from(itinerary_persistence) << 1)
            | (u8::from(itinerary_view.itinerary_audio_guard) << 2)
    };
    for itinerary_item in itinerary_list {
        unsafe { conduct_string_send(itinerary_context, itinerary_sink, &itinerary_item) };
    }
    0
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn itinerary_stage_commit(
    conduct_session: *mut ConductSession,
    itinerary_tab: *const [u8; 16],
    itinerary_name: *const u16,
    itinerary_stage_length: usize,
    itinerary_field: *const u16,
    itinerary_field_length: usize,
    itinerary_value: *const u16,
    itinerary_value_length: usize,
    itinerary_path: *const u16,
    itinerary_path_length: usize,
) -> u8 {
    let itinerary_board = itinerary_board_seek(unsafe { &mut *conduct_session });
    let itinerary_tab = unsafe { *itinerary_tab };
    let itinerary_name = unsafe { conduct_wide_read(itinerary_name, itinerary_stage_length) };
    let itinerary_field = unsafe { conduct_wide_read(itinerary_field, itinerary_field_length) };
    let itinerary_value = unsafe { conduct_wide_read(itinerary_value, itinerary_value_length) };
    let itinerary_list = unsafe { itinerary_paths_read(itinerary_path, itinerary_path_length) };
    let Some(itinerary_section) = itinerary_section_read(&itinerary_name) else {
        return 4;
    };
    let itinerary_result = match itinerary_section {
        _ if itinerary_field == "persistent" => {
            let Ok(itinerary_flag) = itinerary_value.parse() else {
                return 6;
            };
            WorkbenchEntrance.itinerary_section_persist(
                itinerary_board,
                &itinerary_list,
                itinerary_tab,
                itinerary_section,
                itinerary_flag,
            )
        }
        ItinerarySection::ItinerarySectionSkip => {
            let Ok(itinerary_flag) = itinerary_value.parse() else {
                return 6;
            };
            WorkbenchEntrance.itinerary_omission_set(
                itinerary_board,
                &itinerary_list,
                itinerary_tab,
                itinerary_flag,
            )
        }
        ItinerarySection::ItinerarySectionStage(itinerary_kind) => {
            let Some(itinerary_plan) =
                WorkbenchEntrance.itinerary_audio_read(itinerary_board, itinerary_tab)
            else {
                return 3;
            };
            let Some(mut itinerary_stage) = itinerary_plan
                .itinerary_audio_stage
                .into_iter()
                .find(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind)
            else {
                return 3;
            };
            if itinerary_field_set(&mut itinerary_stage, &itinerary_field, &itinerary_value)
                .is_none()
            {
                return 6;
            }
            WorkbenchEntrance.itinerary_stage_update(
                itinerary_board,
                &itinerary_list,
                itinerary_tab,
                itinerary_stage,
            )
        }
    };
    itinerary_reply_read(itinerary_result)
}
