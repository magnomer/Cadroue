pub mod contract;
mod convert;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::AtelierContract as _;
use cadroue_workbench::cantle::CantleEntrance;
use cadroue_workbench::cantle::contract::{
    CantleContract as _, CantleEdit, CantleGroup, CantleHistory, CantleRefusal, CantleSnapshot,
};
use cadroue_workbench::footage::FootageEntrance;
use cadroue_workbench::footage::contract::{FootageContract as _, FootageTab};
use cadroue_workbench::preference::PreferenceEntrance;
use cadroue_workbench::preference::contract::PreferenceContract as _;

use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_number_build, conduct_slice_read, conduct_wide_read};
use crate::episode::contract::{EpisodeEditInput, EpisodeViewSink};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn episode_selection_commit(
    conduct_session: *mut ConductSession,
    episode_opening: u64,
    episode_selection: *const u64,
    episode_count: usize,
    episode_anchor_flag: u8,
    episode_anchor: u64,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let episode_selection =
        unsafe { conduct_slice_read(episode_selection, episode_count) }.to_vec();
    let episode_anchor = (episode_anchor_flag != 0).then_some(episode_anchor);
    let cantle_history = match episode_draft_seek(conduct_session, episode_opening, false) {
        Ok(cantle_history) => cantle_history,
        Err(episode_verdict) => return episode_verdict,
    };
    match CantleEntrance.cantle_selection_set(cantle_history, episode_selection, episode_anchor) {
        Ok(_) => 1,
        Err(cantle_refusal) => convert::episode_refusal_convert(cantle_refusal),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn episode_edit_commit(
    conduct_session: *mut ConductSession,
    episode_opening: u64,
    episode_input: *const EpisodeEditInput,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let Some(cantle_edit) = (unsafe { episode_edit_build(&*episode_input) }) else {
        return 13;
    };
    let cantle_overlap_permission = PreferenceEntrance
        .preference_overlap_read(&conduct_session.conduct_atelier.atelier_preference);
    let cantle_history = match episode_draft_seek(conduct_session, episode_opening, true) {
        Ok(cantle_history) => cantle_history,
        Err(episode_verdict) => return episode_verdict,
    };
    let cantle_result =
        CantleEntrance.cantle_edit_apply(cantle_history, cantle_edit, cantle_overlap_permission);
    convert::episode_reply_write(cantle_result)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn episode_read(
    conduct_session: *const ConductSession,
    episode_opening: u64,
    conduct_context: isize,
    episode_sink: EpisodeViewSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let (episode_verdict, footage_tab, cantle_snapshot) =
        match episode_tab_read(conduct_session, episode_opening) {
            Ok((episode_tab, footage_tab)) => {
                match episode_draft_read(conduct_session, episode_tab) {
                    Ok(cantle_snapshot) => (1, Some(footage_tab), cantle_snapshot),
                    Err(episode_verdict) => (episode_verdict, None, None),
                }
            }
            Err(episode_verdict) => (episode_verdict, None, None),
        };
    let episode_sections = convert::episode_sections_build(cantle_snapshot.as_ref());
    let episode_snapshot = convert::episode_view_build(
        episode_verdict,
        footage_tab,
        cantle_snapshot.as_ref(),
        &episode_sections,
    );
    unsafe { episode_sink(conduct_context, &episode_snapshot) };
}

unsafe fn episode_edit_build<'order>(
    episode_input: &EpisodeEditInput,
) -> Option<CantleEdit<'order>> {
    let episode_word = conduct_number_build(
        episode_input.episode_first_word,
        episode_input.episode_second_word,
    );
    match episode_input.episode_edit_kind {
        0 => Some(CantleEdit::CantleEditClearance),
        1 => Some(CantleEdit::CantleEditSorting),
        2 => Some(CantleEdit::CantleEditPast),
        3 => Some(CantleEdit::CantleEditFuture),
        4 => Some(CantleEdit::CantleEditAddition(episode_word)),
        5 => Some(CantleEdit::CantleEditOrigin(episode_word)),
        6 => Some(CantleEdit::CantleEditEnd(episode_word)),
        7 => Some(CantleEdit::CantleEditDivision(episode_word)),
        8 => Some(CantleEdit::CantleEditVisibility(
            episode_input.episode_first_word,
            episode_input.episode_second_word != 0,
        )),
        9 => {
            let episode_selection = unsafe {
                conduct_slice_read(
                    episode_input.episode_selection,
                    episode_input.episode_selection_count,
                )
            };
            Some(CantleEdit::CantleEditRemoval(episode_selection.to_vec()))
        }
        10 => {
            let cantle_order = unsafe {
                conduct_slice_read(
                    episode_input.episode_order,
                    episode_input.episode_order_count,
                )
            };
            let cantle_selection = unsafe {
                conduct_slice_read(
                    episode_input.episode_selection,
                    episode_input.episode_selection_count,
                )
            };
            Some(CantleEdit::CantleEditGroup(CantleGroup {
                cantle_order,
                cantle_selection,
                cantle_anchor: episode_input.episode_first_word,
                cantle_target: episode_input.episode_second_word,
            }))
        }
        11 => {
            let episode_name_input = unsafe { &*episode_input.episode_name_input };
            let episode_name = unsafe {
                conduct_wide_read(
                    episode_name_input.episode_name_unit,
                    episode_name_input.episode_name_length,
                )
            };
            let episode_prefix = unsafe {
                conduct_wide_read(
                    episode_name_input.episode_prefix_unit,
                    episode_name_input.episode_prefix_length,
                )
            };
            let episode_suffix = unsafe {
                conduct_wide_read(
                    episode_name_input.episode_suffix_unit,
                    episode_name_input.episode_suffix_length,
                )
            };
            Some(CantleEdit::CantleEditNaming(
                episode_input.episode_first_word,
                episode_name,
                episode_prefix,
                episode_suffix,
            ))
        }
        _ => None,
    }
}

fn episode_tab_read<'session>(
    conduct_session: &'session ConductSession,
    episode_opening: u64,
) -> Result<([u8; 16], &'session FootageTab), u8> {
    let atelier_rack = &conduct_session.conduct_atelier.atelier_rack;
    let episode_tab = AtelierEntrance
        .atelier_stall_find(atelier_rack, episode_opening)
        .ok_or(2u8)?;
    let footage_session = AtelierEntrance
        .atelier_stall_read(atelier_rack, episode_tab)
        .ok_or(2u8)?;
    let footage_tab = FootageEntrance
        .footage_tab_read(footage_session, episode_opening)
        .ok_or(9u8)?;
    Ok((episode_tab, footage_tab))
}

fn episode_draft_read(
    conduct_session: &ConductSession,
    episode_tab: [u8; 16],
) -> Result<Option<CantleSnapshot>, u8> {
    let Some(cantle_history) = conduct_session
        .conduct_atelier
        .atelier_cantle
        .get(&episode_tab)
    else {
        return Ok(None);
    };
    match CantleEntrance.cantle_draft_read(cantle_history) {
        Ok(cantle_snapshot) => Ok(Some(cantle_snapshot)),
        Err(CantleRefusal::CantleRefusalAbsence) => Ok(None),
        Err(cantle_refusal) => Err(convert::episode_refusal_convert(cantle_refusal)),
    }
}

fn episode_draft_seek<'session>(
    conduct_session: &'session mut ConductSession,
    episode_opening: u64,
    episode_edit_flag: bool,
) -> Result<&'session mut CantleHistory, u8> {
    let (episode_tab, footage_tab) = episode_tab_read(conduct_session, episode_opening)?;
    if episode_edit_flag && footage_tab.footage_tab_restriction {
        return Err(6);
    }
    conduct_session
        .conduct_atelier
        .atelier_cantle
        .get_mut(&episode_tab)
        .ok_or(8)
}
