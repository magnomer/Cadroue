use alloc::{string::String, vec::Vec};

use crate::formulary::contract::FormularyEntry;
use crate::lading::contract::{LadingEntry, LadingSnapshot};
use crate::sortie::contract::{
    SortieChainStage, SortieGesture, SortieKind, SortieRelayRoutes, SortieTarget, SortieTrack,
};

use super::course;
use super::session::SortieSession;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum SortiePriority {
    #[default]
    SortieStandardPriority,
    SortieHighPriority,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct SortieMember {
    pub(super) sortie_member_ordinal: usize,
    pub(super) sortie_member_entry: LadingEntry,
    pub(super) sortie_member_tracks: Option<Vec<SortieTrack>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct SortieDelivery {
    pub(super) sortie_delivery_kind: SortieKind,
    pub(super) sortie_delivery_selection: Option<FormularyEntry>,
    pub(super) sortie_delivery_relay: Option<SortieTarget>,
    pub(super) sortie_delivery_routes: SortieRelayRoutes,
    pub(super) sortie_delivery_priority: SortiePriority,
    pub(super) sortie_delivery_title: String,
    pub(super) sortie_delivery_origin: [u8; 16],
}

pub(super) fn sortie_target_read(
    sortie_session: &SortieSession,
    sortie_origin: [u8; 16],
    sortie_override: Option<(SortieTarget, [u8; 16])>,
) -> ([u8; 16], SortieTarget) {
    if let Some((sortie_target, sortie_source)) = sortie_override
        && sortie_source != [0; 16]
    {
        return (sortie_source, sortie_target);
    }
    (
        sortie_origin,
        course::sortie_board_find(sortie_session, sortie_origin).sortie_board_target,
    )
}

pub(super) fn sortie_members_build(sortie_sources: LadingSnapshot) -> Vec<SortieMember> {
    sortie_sources
        .lading_snapshot_entries
        .into_iter()
        .enumerate()
        .map(|(sortie_ordinal, sortie_entry)| SortieMember {
            sortie_member_ordinal: sortie_ordinal,
            sortie_member_entry: sortie_entry,
            sortie_member_tracks: None,
        })
        .collect()
}

pub(super) fn sortie_delivery_build(
    sortie_kind: SortieKind,
    sortie_delivery_selection: Option<FormularyEntry>,
    sortie_target: Option<SortieTarget>,
    sortie_origin: [u8; 16],
    sortie_title: String,
    sortie_routes: &SortieRelayRoutes,
) -> SortieDelivery {
    SortieDelivery {
        sortie_delivery_kind: sortie_kind,
        sortie_delivery_selection,
        sortie_delivery_relay: sortie_target,
        sortie_delivery_routes: sortie_routes.clone(),
        sortie_delivery_priority: sortie_gesture_resolve(SortieGesture::SortieGestureTotality),
        sortie_delivery_title: sortie_title,
        sortie_delivery_origin: sortie_origin,
    }
}

pub(super) fn sortie_gesture_resolve(sortie_gesture: SortieGesture) -> SortiePriority {
    match sortie_gesture {
        SortieGesture::SortieGestureList | SortieGesture::SortieGestureTotality => {
            SortiePriority::SortieStandardPriority
        }
        SortieGesture::SortieGestureExecution => SortiePriority::SortieHighPriority,
    }
}

pub(super) fn sortie_relay_read(
    sortie_stage: &SortieChainStage,
) -> Option<(SortieTarget, [u8; 16])> {
    let sortie_target = match sortie_stage.sortie_stage_target {
        sortie_tab if sortie_tab == [0; 16] => return None,
        crate::sortie::contract::SORTIE_FINISH_TARGET => SortieTarget::SortieTargetEnding,
        sortie_tab => SortieTarget::SortieTargetTab(sortie_tab),
    };
    Some((sortie_target, sortie_stage.sortie_stage_key))
}
