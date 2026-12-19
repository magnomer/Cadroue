use alloc::{string::String, vec::Vec};

use cadroue_application::depot::contract::{
    DepotMetadata, DepotStoredFact, DepotStoredPriority, DepotStoredRelay, DepotStoredTarget,
    DepotWorkEntry,
};
use cadroue_application::wharf::contract::{
    WharfItemOrder, WharfKind, WharfMoment, WharfPiece, WharfProfile, WharfStream, WharfTrack,
};

use crate::cantle::contract::CantlePiece;
use crate::footage::contract::FootageStream;
use crate::formulary::contract::FormularyEntry;
use crate::itinerary::contract::ItineraryAudioRetention;
use crate::lading::contract::LadingEntry;
use crate::sortie::contract::{
    SortieChainStage, SortieCohortGroup, SortieKind, SortieRefusal, SortieTarget, SortieTrack,
};

use super::intent::SortieIntent;
use super::plan::{SortieDelivery, SortiePriority};

pub(super) struct SortieStageOrder<'sortie> {
    pub(super) sortie_stage_item: &'sortie SortieChainStage,
    pub(super) sortie_stage_batch: [u8; 16],
    pub(super) sortie_stage_paths: &'sortie [String],
    pub(super) sortie_stage_retention: &'sortie ItineraryAudioRetention,
}

pub(super) struct SortieProposalDraft<'draft> {
    sortie_draft_batch: [u8; 16],
    sortie_draft_kind: SortieKind,
    sortie_draft_source: String,
    sortie_draft_selection: &'draft FormularyEntry,
    sortie_draft_tracks: Option<Vec<SortieTrack>>,
    sortie_draft_section: Option<WharfPiece>,
    sortie_draft_piece: Option<(usize, &'draft CantlePiece)>,
    sortie_draft_base: String,
    sortie_draft_intent: SortieIntent,
    sortie_draft_tab: [u8; 16],
    sortie_draft_title: &'draft str,
    sortie_draft_priority: SortiePriority,
    sortie_draft_relay: Option<(SortieTarget, [u8; 16])>,
    sortie_draft_stage: Option<[u8; 16]>,
}

pub(super) const fn sortie_kind_resolve(sortie_kind: SortieKind) -> WharfKind {
    match sortie_kind {
        SortieKind::SortieKindDivision => WharfKind::WharfKindDivision,
        SortieKind::SortieKindEdit => WharfKind::WharfKindEdit,
        SortieKind::SortieKindFix => WharfKind::WharfKindFix,
        SortieKind::SortieKindAudio => WharfKind::WharfKindAudio,
        SortieKind::SortieKindConversion => WharfKind::WharfKindConversion,
        SortieKind::SortieKindCombination => WharfKind::WharfKindCombination,
    }
}

pub(super) fn sortie_piece_convert(sortie_piece: &CantlePiece) -> WharfPiece {
    WharfPiece {
        wharf_piece_origin: sortie_piece.cantle_piece_origin,
        wharf_piece_end: sortie_piece.cantle_piece_end,
        wharf_piece_concealment: sortie_piece.cantle_piece_concealment,
    }
}

fn sortie_tracks_convert(sortie_tracks: &[SortieTrack]) -> Vec<WharfTrack> {
    let mut wharf_tracks: Vec<WharfTrack> = sortie_tracks
        .iter()
        .map(|sortie_track| WharfTrack {
            wharf_track_index: sortie_track.sortie_track_index,
            wharf_track_stream: match sortie_track.sortie_track_stream {
                FootageStream::FootageStreamVideo => WharfStream::WharfStreamVideo,
                FootageStream::FootageStreamAudio => WharfStream::WharfStreamAudio,
            },
        })
        .collect();
    wharf_tracks.sort_by_key(|wharf_track| wharf_track.wharf_track_index);
    wharf_tracks
}

pub(super) fn sortie_candidate_prepare(
    sortie_tab: [u8; 16],
    sortie_kind: SortieKind,
    sortie_source: &str,
    sortie_title: &str,
    sortie_priority: SortiePriority,
    sortie_selection: &FormularyEntry,
    sortie_batch: Option<[u8; 16]>,
    sortie_relay: (SortieTarget, [u8; 16]),
    sortie_tracks: Option<Vec<SortieTrack>>,
    sortie_sections: &[CantlePiece],
    sortie_intent: SortieIntent,
) -> Result<Vec<DepotWorkEntry>, SortieRefusal> {
    let sortie_pieces: Vec<Option<&CantlePiece>> = if sortie_kind == SortieKind::SortieKindDivision
    {
        if sortie_sections.is_empty() {
            return Err(SortieRefusal::SortieRefusalEmptiness);
        }
        sortie_sections.iter().map(Some).collect()
    } else {
        alloc::vec![None]
    };
    Ok(sortie_pieces
        .into_iter()
        .enumerate()
        .map(|(sortie_ordinal, sortie_sec)| {
            sortie_proposal_build(
                sortie_ordinal,
                None,
                &SortieProposalDraft {
                    sortie_draft_batch: sortie_batch.unwrap_or([0; 16]),
                    sortie_draft_kind: sortie_kind,
                    sortie_draft_source: String::from(sortie_source),
                    sortie_draft_selection: sortie_selection,
                    sortie_draft_tracks: sortie_tracks.clone(),
                    sortie_draft_section: sortie_sec.map(sortie_piece_convert),
                    sortie_draft_piece: sortie_sec
                        .map(|sortie_piece| (sortie_ordinal, sortie_piece)),
                    sortie_draft_base: String::new(),
                    sortie_draft_intent: sortie_intent.clone(),
                    sortie_draft_tab: sortie_tab,
                    sortie_draft_title: sortie_title,
                    sortie_draft_priority: sortie_priority,
                    sortie_draft_relay: Some(sortie_relay),
                    sortie_draft_stage: None,
                },
            )
        })
        .collect())
}

pub(super) fn sortie_combination_build(
    sortie_tab: [u8; 16],
    sortie_title: &str,
    sortie_priority: SortiePriority,
    sortie_selection: Option<&FormularyEntry>,
    sortie_relay: Option<(SortieTarget, [u8; 16])>,
    sortie_stage: Option<[u8; 16]>,
    sortie_groups: &[SortieCohortGroup],
) -> Vec<DepotWorkEntry> {
    let sortie_profile = sortie_selection.map(super::record::sortie_profile_convert);
    let sortie_metadata = sortie_metadata_resolve(
        sortie_tab,
        sortie_title,
        sortie_priority,
        sortie_relay,
        sortie_stage,
    );
    let sortie_intent = SortieIntent::default();
    let mut sortie_entries = Vec::new();
    for (sortie_ordinal, sortie_group) in sortie_groups.iter().enumerate() {
        for (sortie_index, sortie_member) in sortie_group.sortie_group_members.iter().enumerate() {
            let (depot_entry_order, depot_entry_metadata) = if sortie_index == 0 {
                let depot_order = sortie_profile.as_ref().map(|wharf_profile| {
                    sortie_order_create(
                        sortie_group.sortie_group_batch,
                        WharfKind::WharfKindCombination,
                        sortie_member.sortie_member_path.clone(),
                        wharf_profile.clone(),
                        sortie_group.sortie_group_name.clone(),
                        (None, None, &sortie_intent, None),
                    )
                });
                (depot_order, sortie_metadata.clone())
            } else {
                (None, sortie_metadata_create())
            };
            sortie_entries.push(DepotWorkEntry {
                depot_entry_ordinal: sortie_ordinal,
                depot_entry_path: sortie_member.sortie_member_path.clone(),
                depot_entry_batch: sortie_member.sortie_member_batch,
                depot_entry_seal: sortie_member.sortie_member_seal,
                depot_entry_order,
                depot_entry_metadata,
                depot_entry_group: Some(sortie_ordinal),
            });
        }
    }
    sortie_entries
}

pub(super) fn sortie_stage_build<'draft>(
    sortie_order: &'draft SortieStageOrder<'draft>,
    sortie_kind: SortieKind,
    sortie_selection: &'draft FormularyEntry,
    (sortie_source, sortie_group): (String, Option<String>),
    sortie_intent: SortieIntent,
) -> SortieProposalDraft<'draft> {
    let sortie_stage = sortie_order.sortie_stage_item;
    SortieProposalDraft {
        sortie_draft_batch: sortie_order.sortie_stage_batch,
        sortie_draft_kind: sortie_kind,
        sortie_draft_source: sortie_source,
        sortie_draft_selection: sortie_selection,
        sortie_draft_tracks: None,
        sortie_draft_section: None,
        sortie_draft_piece: None,
        sortie_draft_base: sortie_group.unwrap_or_default(),
        sortie_draft_intent: sortie_intent,
        sortie_draft_tab: sortie_stage.sortie_stage_tab,
        sortie_draft_title: &sortie_stage.sortie_stage_title,
        sortie_draft_priority: SortiePriority::SortieStandardPriority,
        sortie_draft_relay: super::plan::sortie_relay_read(sortie_stage),
        sortie_draft_stage: Some(sortie_stage.sortie_stage_key),
    }
}

pub(super) fn sortie_member_build<'draft>(
    sortie_delivery: &'draft SortieDelivery,
    sortie_entry: &LadingEntry,
    sortie_selection: &'draft FormularyEntry,
    sortie_intent: SortieIntent,
    sortie_tracks: Option<Vec<SortieTrack>>,
) -> SortieProposalDraft<'draft> {
    let sortie_relay = sortie_delivery
        .sortie_delivery_routes
        .get(&sortie_entry.lading_entry_batch)
        .copied()
        .or_else(|| {
            sortie_delivery
                .sortie_delivery_relay
                .map(|sortie_target| (sortie_target, sortie_delivery.sortie_delivery_origin))
        });
    SortieProposalDraft {
        sortie_draft_batch: sortie_entry.lading_entry_batch,
        sortie_draft_kind: sortie_delivery.sortie_delivery_kind,
        sortie_draft_source: sortie_entry.lading_entry_path.clone(),
        sortie_draft_selection: sortie_selection,
        sortie_draft_tracks: sortie_tracks,
        sortie_draft_section: None,
        sortie_draft_piece: None,
        sortie_draft_base: String::new(),
        sortie_draft_intent: sortie_intent,
        sortie_draft_tab: sortie_delivery.sortie_delivery_origin,
        sortie_draft_title: &sortie_delivery.sortie_delivery_title,
        sortie_draft_priority: sortie_delivery.sortie_delivery_priority,
        sortie_draft_relay: sortie_relay,
        sortie_draft_stage: None,
    }
}

fn sortie_order_create(
    wharf_item_batch: [u8; 16],
    wharf_item_kind: WharfKind,
    wharf_item_source: String,
    wharf_item_profile: WharfProfile,
    wharf_item_base: String,
    (wharf_item_section, sortie_piece, sortie_intent, wharf_item_tracks): (
        Option<WharfPiece>,
        Option<(usize, &CantlePiece)>,
        &SortieIntent,
        Option<Vec<WharfTrack>>,
    ),
) -> WharfItemOrder {
    WharfItemOrder {
        wharf_item_work: [0; 16],
        wharf_item_batch,
        wharf_item_kind,
        wharf_item_source,
        wharf_item_profile,
        wharf_item_section,
        wharf_item_duration: None,
        wharf_item_base,
        wharf_item_number: sortie_piece.map_or(1, |(sortie_number, _)| sortie_number + 1),
        wharf_item_name: sortie_piece
            .map(|(_, sortie_piece)| sortie_piece.cantle_piece_name.clone())
            .unwrap_or_default(),
        wharf_item_prefix: sortie_piece
            .map(|(_, sortie_piece)| sortie_piece.cantle_piece_prefix.clone())
            .unwrap_or_default(),
        wharf_item_suffix: sortie_piece
            .map(|(_, sortie_piece)| sortie_piece.cantle_piece_suffix.clone())
            .unwrap_or_default(),
        wharf_item_moment: WharfMoment {
            wharf_moment_ticks: 0,
            wharf_moment_offset: 0,
        },
        wharf_item_crop: sortie_intent.sortie_intent_crop,
        wharf_item_video: sortie_intent.sortie_intent_color.clone(),
        wharf_item_audio: sortie_intent.sortie_intent_audio.clone(),
        wharf_item_fix: sortie_intent.sortie_intent_fix.clone(),
        wharf_item_sources: Vec::new(),
        wharf_item_dossiers: Vec::new(),
        wharf_item_media: None,
        wharf_item_tracks,
    }
}

pub(super) fn sortie_item_build(sortie_draft: &SortieProposalDraft<'_>) -> WharfItemOrder {
    sortie_order_create(
        sortie_draft.sortie_draft_batch,
        sortie_kind_resolve(sortie_draft.sortie_draft_kind),
        sortie_draft.sortie_draft_source.clone(),
        super::record::sortie_profile_convert(sortie_draft.sortie_draft_selection),
        sortie_draft.sortie_draft_base.clone(),
        (
            sortie_draft.sortie_draft_section,
            sortie_draft.sortie_draft_piece,
            &sortie_draft.sortie_draft_intent,
            sortie_draft
                .sortie_draft_tracks
                .as_deref()
                .map(sortie_tracks_convert),
        ),
    )
}

pub(super) fn sortie_proposal_build(
    sortie_ordinal: usize,
    sortie_group: Option<usize>,
    sortie_draft: &SortieProposalDraft<'_>,
) -> DepotWorkEntry {
    DepotWorkEntry {
        depot_entry_ordinal: sortie_ordinal,
        depot_entry_path: sortie_draft.sortie_draft_source.clone(),
        depot_entry_batch: sortie_draft
            .sortie_draft_stage
            .map_or(sortie_draft.sortie_draft_batch, |_| [0; 16]),
        depot_entry_seal: false,
        depot_entry_order: Some(sortie_item_build(sortie_draft)),
        depot_entry_metadata: sortie_metadata_build(sortie_draft),
        depot_entry_group: sortie_group,
    }
}

pub(super) fn sortie_metadata_create() -> DepotMetadata {
    DepotMetadata {
        depot_tab: DepotStoredFact::DepotAbsence,
        depot_title: DepotStoredFact::DepotAbsence,
        depot_priority: DepotStoredFact::DepotAbsence,
        depot_stage: DepotStoredFact::DepotAbsence,
        depot_relay: DepotStoredFact::DepotAbsence,
        depot_attempt: DepotStoredFact::DepotAbsence,
        depot_phase: DepotStoredFact::DepotAbsence,
        depot_merge_seconds: DepotStoredFact::DepotAbsence,
        depot_source_fact: DepotStoredFact::DepotAbsence,
        depot_output_fact: DepotStoredFact::DepotAbsence,
    }
}

pub(super) fn sortie_metadata_build(sortie_draft: &SortieProposalDraft<'_>) -> DepotMetadata {
    sortie_metadata_resolve(
        sortie_draft.sortie_draft_tab,
        sortie_draft.sortie_draft_title,
        sortie_draft.sortie_draft_priority,
        sortie_draft.sortie_draft_relay,
        sortie_draft.sortie_draft_stage,
    )
}

fn sortie_metadata_resolve(
    sortie_tab: [u8; 16],
    sortie_title: &str,
    sortie_priority: SortiePriority,
    sortie_relay: Option<(SortieTarget, [u8; 16])>,
    sortie_stage: Option<[u8; 16]>,
) -> DepotMetadata {
    let depot_relay = match sortie_relay {
        Some((SortieTarget::SortieTargetAbsence, _)) | None => DepotStoredFact::DepotAbsence,
        Some((sortie_target, sortie_source)) => DepotStoredFact::DepotValue(DepotStoredRelay {
            depot_identity: sortie_source,
            depot_target: match sortie_target {
                SortieTarget::SortieTargetAbsence => DepotStoredTarget::DepotTargetAbsence,
                SortieTarget::SortieTargetEnding => DepotStoredTarget::DepotTargetEnding,
                SortieTarget::SortieTargetTab(sortie_destination) => {
                    DepotStoredTarget::DepotTargetTab(sortie_destination)
                }
            },
            depot_process: DepotStoredFact::DepotAbsence,
            depot_stamp: DepotStoredFact::DepotAbsence,
        }),
    };
    DepotMetadata {
        depot_tab: (sortie_tab != [0; 16])
            .then_some(sortie_tab)
            .map_or(DepotStoredFact::DepotAbsence, DepotStoredFact::DepotValue),
        depot_title: (!sortie_title.is_empty())
            .then(|| String::from(sortie_title))
            .map_or(DepotStoredFact::DepotAbsence, DepotStoredFact::DepotValue),
        depot_priority: DepotStoredFact::DepotValue(match sortie_priority {
            SortiePriority::SortieStandardPriority => DepotStoredPriority::DepotStandardPriority,
            SortiePriority::SortieHighPriority => DepotStoredPriority::DepotHighPriority,
        }),
        depot_stage: sortie_stage
            .filter(|sortie_key| *sortie_key != [0; 16])
            .map_or(DepotStoredFact::DepotAbsence, DepotStoredFact::DepotValue),
        depot_relay,
        ..sortie_metadata_create()
    }
}
