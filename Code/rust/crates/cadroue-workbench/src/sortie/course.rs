use alloc::{string::String, vec::Vec};

use crate::cantle::contract::CantlePiece;
use crate::lading::contract::LadingEntry;
use crate::quire::contract::{QuireKind, QuireTitle};
use crate::sortie::contract::{
    SortieAction, SortieFace, SortieKind, SortieOption, SortieReason, SortieRefusal, SortieTarget,
    SortieView,
};

use super::session::{SortieBoard, SortieSession};

pub(super) fn sortie_action_read(
    sortie_action: &SortieAction<'_>,
) -> Result<SortieKind, SortieRefusal> {
    Ok(
        match sortie_action
            .sortie_kind
            .ok_or(SortieRefusal::SortieRefusalIdentifier)?
        {
            QuireKind::QuireKindDivision => SortieKind::SortieKindDivision,
            QuireKind::QuireKindEdit => SortieKind::SortieKindEdit,
            QuireKind::QuireKindFix => SortieKind::SortieKindFix,
            QuireKind::QuireKindAudio => SortieKind::SortieKindAudio,
            QuireKind::QuireKindConversion => SortieKind::SortieKindConversion,
            QuireKind::QuireKindMerger => SortieKind::SortieKindCombination,
            _ => return Err(SortieRefusal::SortieRefusalIncompatibility),
        },
    )
}

pub(super) fn sortie_board_find(
    sortie_session: &SortieSession,
    sortie_tab: [u8; 16],
) -> SortieBoard {
    sortie_session
        .sortie_board_map
        .get(&sortie_tab)
        .copied()
        .unwrap_or_default()
}

fn sortie_board_prepare(
    sortie_session: &mut SortieSession,
    sortie_tab: [u8; 16],
) -> Result<&mut SortieBoard, SortieReason> {
    if sortie_tab == [0; 16] {
        return Err(SortieReason::SortieReasonIdentifier);
    }
    Ok(sortie_session
        .sortie_board_map
        .entry(sortie_tab)
        .or_default())
}

pub(super) fn sortie_board_remove(sortie_session: &mut SortieSession, sortie_tab: [u8; 16]) {
    sortie_session.sortie_board_map.remove(&sortie_tab);
    for sortie_board in sortie_session.sortie_board_map.values_mut() {
        if sortie_board.sortie_board_target == SortieTarget::SortieTargetTab(sortie_tab) {
            sortie_board.sortie_board_target = SortieTarget::SortieTargetAbsence;
        }
    }
}

pub(super) fn sortie_view_read(
    sortie_session: &SortieSession,
    sortie_tab: [u8; 16],
) -> Result<SortieView, SortieRefusal> {
    if sortie_tab == [0; 16] {
        return Err(SortieRefusal::SortieRefusalIdentifier);
    }
    let sortie_board = sortie_board_find(sortie_session, sortie_tab);
    Ok(SortieView {
        sortie_view_target: sortie_board.sortie_board_target,
        sortie_view_automation: sortie_board.sortie_board_automation,
        sortie_view_ending: true,
    })
}

pub(super) fn sortie_route_read(
    sortie_session: &SortieSession,
) -> Vec<([u8; 16], SortieTarget, bool)> {
    sortie_session
        .sortie_board_map
        .iter()
        .map(|(&sortie_tab, sortie_board)| {
            (
                sortie_tab,
                sortie_board.sortie_board_target,
                sortie_board.sortie_board_automation,
            )
        })
        .collect()
}

pub(super) fn sortie_sections_filter(sortie_sections: &[CantlePiece]) -> Vec<CantlePiece> {
    sortie_sections
        .iter()
        .filter(|sortie_piece| !sortie_piece.cantle_piece_concealment)
        .cloned()
        .collect()
}

pub(super) fn sortie_batch_find(
    sortie_entries: &[LadingEntry],
    sortie_entry_keys: &[String],
    sortie_source_key: &str,
) -> Option<[u8; 16]> {
    if sortie_source_key.is_empty() {
        return None;
    }
    sortie_entries
        .iter()
        .zip(sortie_entry_keys.iter())
        .find(|(sortie_entry, sortie_key)| {
            sortie_entry.lading_entry_batch != [0; 16] && sortie_key.as_str() == sortie_source_key
        })
        .map(|(sortie_entry, _)| sortie_entry.lading_entry_batch)
}

pub(super) const fn sortie_destination_read(sortie_target: SortieTarget) -> Option<[u8; 16]> {
    match sortie_target {
        SortieTarget::SortieTargetTab(sortie_destination) => Some(sortie_destination),
        SortieTarget::SortieTargetAbsence | SortieTarget::SortieTargetEnding => None,
    }
}

pub(super) fn sortie_face_read(
    sortie_session: &SortieSession,
    sortie_tab: [u8; 16],
    sortie_origin: Option<QuireKind>,
    quire_titles: &[QuireTitle],
) -> Result<SortieFace, SortieReason> {
    let sortie_origin_kind = sortie_origin.ok_or(SortieReason::SortieReasonAbsence)?;
    let sortie_view = sortie_view_read(sortie_session, sortie_tab)
        .map_err(|_| SortieReason::SortieReasonIdentifier)?;
    Ok(sortie_face_build(
        sortie_view,
        sortie_tab,
        sortie_origin_kind,
        quire_titles,
    ))
}

pub(super) fn sortie_target_apply(
    sortie_session: &mut SortieSession,
    sortie_tab: [u8; 16],
    sortie_target: SortieTarget,
    sortie_origin: Option<QuireKind>,
    sortie_destination: Option<QuireKind>,
) -> Result<bool, SortieReason> {
    sortie_target_check(sortie_tab, sortie_origin, sortie_target, sortie_destination)?;
    let sortie_board = sortie_board_prepare(sortie_session, sortie_tab)?;
    let sortie_difference = sortie_board.sortie_board_target != sortie_target;
    sortie_board.sortie_board_target = sortie_target;
    Ok(sortie_difference)
}

pub(super) fn sortie_automation_apply(
    sortie_session: &mut SortieSession,
    sortie_tab: [u8; 16],
    sortie_automation: bool,
    sortie_origin: Option<QuireKind>,
) -> Result<bool, SortieReason> {
    sortie_automation_check(sortie_origin)?;
    let sortie_board = sortie_board_prepare(sortie_session, sortie_tab)?;
    let sortie_difference = sortie_board.sortie_board_automation != sortie_automation;
    sortie_board.sortie_board_automation = sortie_automation;
    Ok(sortie_difference)
}

const fn sortie_visibility_check(sortie_origin_kind: QuireKind) -> bool {
    !matches!(
        sortie_origin_kind,
        QuireKind::QuireKindChannel | QuireKind::QuireKindBatch
    )
}

const fn sortie_auto_check(sortie_origin_kind: QuireKind) -> bool {
    !matches!(sortie_origin_kind, QuireKind::QuireKindBatch)
}

const fn sortie_automation_check(
    sortie_origin_kind: Option<QuireKind>,
) -> Result<(), SortieReason> {
    match sortie_origin_kind {
        None => Err(SortieReason::SortieReasonAbsence),
        Some(sortie_kind) if sortie_auto_check(sortie_kind) => Ok(()),
        Some(_) => Err(SortieReason::SortieReasonIncompatibility),
    }
}

fn sortie_target_check(
    sortie_tab: [u8; 16],
    sortie_origin_kind: Option<QuireKind>,
    sortie_target: SortieTarget,
    sortie_destination_kind: Option<QuireKind>,
) -> Result<(), SortieReason> {
    match sortie_origin_kind {
        None => return Err(SortieReason::SortieReasonAbsence),
        Some(sortie_kind) if sortie_visibility_check(sortie_kind) => {}
        Some(_) => return Err(SortieReason::SortieReasonIncompatibility),
    }
    if let SortieTarget::SortieTargetTab(sortie_destination) = sortie_target {
        if sortie_destination == sortie_tab {
            return Err(SortieReason::SortieReasonCycle);
        }
        match sortie_destination_kind {
            None => return Err(SortieReason::SortieReasonAbsence),
            Some(QuireKind::QuireKindBatch) => {
                return Err(SortieReason::SortieReasonIncompatibility);
            }
            Some(_) => {}
        }
    }
    Ok(())
}

fn sortie_face_build(
    sortie_view: SortieView,
    sortie_tab: [u8; 16],
    sortie_origin_kind: QuireKind,
    quire_titles: &[QuireTitle],
) -> SortieFace {
    let sortie_face_visibility = sortie_visibility_check(sortie_origin_kind);
    let sortie_auto_visibility = sortie_auto_check(sortie_origin_kind);
    let mut sortie_face_options =
        Vec::from([sortie_option_build(SortieTarget::SortieTargetAbsence)]);
    for quire_title in quire_titles {
        if quire_title.quire_tab.quire_kind == QuireKind::QuireKindBatch
            || quire_title.quire_tab.quire_identity == sortie_tab
        {
            continue;
        }
        sortie_face_options.push(SortieOption {
            sortie_option_target: SortieTarget::SortieTargetTab(
                quire_title.quire_tab.quire_identity,
            ),
            sortie_option_kind: Some(quire_title.quire_tab.quire_kind),
            sortie_option_ordinal: quire_title.quire_ordinal,
            sortie_option_name: quire_title.quire_tab.quire_name.clone(),
        });
    }
    if sortie_view.sortie_view_ending {
        sortie_face_options.push(sortie_option_build(SortieTarget::SortieTargetEnding));
    }
    let mut sortie_face_target = sortie_view.sortie_view_target;
    if !sortie_face_options
        .iter()
        .any(|sortie_option| sortie_option.sortie_option_target == sortie_face_target)
    {
        sortie_face_target = SortieTarget::SortieTargetAbsence;
    }
    SortieFace {
        sortie_face_options,
        sortie_face_target,
        sortie_face_automation: sortie_view.sortie_view_automation,
        sortie_face_visibility,
        sortie_auto_visibility,
    }
}

fn sortie_option_build(sortie_target: SortieTarget) -> SortieOption {
    SortieOption {
        sortie_option_target: sortie_target,
        sortie_option_kind: None,
        sortie_option_ordinal: None,
        sortie_option_name: None,
    }
}
