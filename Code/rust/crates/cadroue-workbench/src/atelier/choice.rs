use alloc::{string::String, vec::Vec};

use crate::atelier::AtelierEntrance;
use crate::atelier::contract::{
    AtelierRefusal, AtelierSession, AtelierTrack, AtelierTrackAnswer, AtelierTrackReading,
    AtelierTrackReason,
};
use crate::atelier::hold;
use crate::footage::contract::{
    FootageSelection, FootageSelectionOrder, FootageSelectionReply, FootageStream, FootageTab,
    FootageTrack,
};
use crate::formulary::contract::{FormularyMode, FormularyRule};
use crate::lading::contract::{LadingSelection, LadingSnapshot};
use crate::quire::contract::QuireKind;
use crate::sortie::contract::{SortieGesture, SortieTrack};

fn atelier_rule_select(
    footage_stream: FootageStream,
    formulary_video: FormularyRule,
    formulary_audio: FormularyRule,
) -> FormularyRule {
    match footage_stream {
        FootageStream::FootageStreamVideo => formulary_video,
        FootageStream::FootageStreamAudio => formulary_audio,
    }
}

fn atelier_seed_read(
    footage_tracks: &[FootageTrack],
    formulary_video: FormularyRule,
    formulary_audio: FormularyRule,
) -> Vec<u32> {
    let mut atelier_video = false;
    let mut atelier_audio = false;
    let mut atelier_seed = Vec::new();
    for footage_track in footage_tracks {
        let formulary_rule = atelier_rule_select(
            footage_track.footage_track_stream,
            formulary_video,
            formulary_audio,
        );
        let atelier_selection = match footage_track.footage_track_stream {
            FootageStream::FootageStreamVideo => !core::mem::replace(&mut atelier_video, true),
            FootageStream::FootageStreamAudio => {
                formulary_rule.formulary_rule_entirety
                    || !core::mem::replace(&mut atelier_audio, true)
            }
        };
        let atelier_eligibility =
            formulary_rule.formulary_rule_inclusion && !formulary_rule.formulary_rule_exclusion;
        if atelier_eligibility && atelier_selection {
            atelier_seed.push(footage_track.footage_track_index);
        }
    }
    atelier_seed
}

fn atelier_reading_build(
    footage_tab: &FootageTab,
    atelier_track_opening: u64,
    formulary_video: FormularyRule,
    formulary_audio: FormularyRule,
) -> AtelierTrackReading {
    let atelier_preset = footage_tab.footage_tab_selection.is_none().then(|| {
        atelier_seed_read(
            &footage_tab.footage_tab_tracks,
            formulary_video,
            formulary_audio,
        )
    });
    let atelier_track_list = footage_tab
        .footage_tab_tracks
        .iter()
        .map(|footage_track| {
            let formulary_rule = atelier_rule_select(
                footage_track.footage_track_stream,
                formulary_video,
                formulary_audio,
            );
            let atelier_selection = match &footage_tab.footage_tab_selection {
                Some(footage_tracks) => footage_tracks.contains(&footage_track.footage_track_index),
                None => atelier_preset.as_ref().is_some_and(|footage_tracks| {
                    footage_tracks.contains(&footage_track.footage_track_index)
                }),
            };
            AtelierTrack {
                atelier_track_index: footage_track.footage_track_index,
                atelier_track_stream: footage_track.footage_track_stream,
                atelier_track_coding: footage_track.footage_track_coding.clone(),
                atelier_track_selection: atelier_selection,
                atelier_track_availability: atelier_selection
                    || !formulary_rule.formulary_rule_exclusion,
            }
        })
        .collect();
    AtelierTrackReading {
        atelier_track_opening,
        atelier_track_inheritance: footage_tab.footage_tab_selection.is_none(),
        atelier_track_list,
    }
}

fn atelier_answer_read(
    atelier_work: &AtelierSession,
    atelier_tab: [u8; 16],
    footage_reply: Option<FootageSelectionReply>,
) -> Result<AtelierTrackAnswer, AtelierRefusal> {
    match footage_reply {
        None => Err(AtelierRefusal::AtelierRefusalStaleness),
        Some(FootageSelectionReply::FootageSelectionAbsence) => {
            Err(AtelierRefusal::AtelierRefusalAbsence)
        }
        Some(FootageSelectionReply::FootageSelectionEmptiness) => Ok(
            AtelierTrackAnswer::AtelierTrackRejection(AtelierTrackReason::AtelierTrackEmptiness),
        ),
        Some(FootageSelectionReply::FootageSelectionStasis) => Ok(
            AtelierTrackAnswer::AtelierTrackRejection(AtelierTrackReason::AtelierTrackStasis),
        ),
        Some(FootageSelectionReply::FootageSelectionAcceptance) => {
            atelier_read_run(atelier_work, atelier_tab)
                .map(AtelierTrackAnswer::AtelierTrackAcceptance)
        }
    }
}

pub(super) fn atelier_source_select<'work>(
    atelier_work: &'work AtelierSession,
    atelier_tab: [u8; 16],
    atelier_division: bool,
    atelier_fallback: Option<&'work str>,
) -> (Option<&'work str>, Option<Vec<SortieTrack>>) {
    if !atelier_division {
        return (atelier_fallback, None);
    }
    let Some((_, footage_tab)) = AtelierEntrance
        .atelier_source_read(&atelier_work.atelier_rack.atelier_stall_list, atelier_tab)
    else {
        return (None, None);
    };
    let atelier_source = footage_tab
        .footage_tab_facts
        .as_ref()
        .map(|(footage_path, _)| footage_path.as_str());
    let atelier_tracks = footage_tab
        .footage_tab_selection
        .as_ref()
        .map(|footage_tracks| {
            footage_tab
                .footage_tab_tracks
                .iter()
                .filter(|footage_track| footage_tracks.contains(&footage_track.footage_track_index))
                .map(|footage_track| SortieTrack {
                    sortie_track_index: footage_track.footage_track_index,
                    sortie_track_stream: footage_track.footage_track_stream,
                })
                .collect()
        });
    (atelier_source, atelier_tracks)
}

pub(super) fn atelier_select(
    atelier_work: &AtelierSession,
    atelier_tab: [u8; 16],
) -> (Option<String>, Option<Vec<SortieTrack>>) {
    let atelier_division = AtelierEntrance.atelier_kind_read(atelier_work, atelier_tab);
    let (atelier_source, atelier_tracks) =
        atelier_source_select(atelier_work, atelier_tab, atelier_division, None);
    (atelier_source.map(String::from), atelier_tracks)
}

pub(super) fn atelier_read_run(
    atelier_work: &AtelierSession,
    atelier_tab: [u8; 16],
) -> Result<AtelierTrackReading, AtelierRefusal> {
    if !AtelierEntrance.atelier_kind_read(atelier_work, atelier_tab) {
        return Err(AtelierRefusal::AtelierRefusalAbsence);
    }
    let (formulary_video, formulary_audio) =
        AtelierEntrance.atelier_rule_read(atelier_work, atelier_tab)?;
    let (atelier_opening, footage_tab) = AtelierEntrance
        .atelier_source_read(&atelier_work.atelier_rack.atelier_stall_list, atelier_tab)
        .ok_or(AtelierRefusal::AtelierRefusalAbsence)?;
    Ok(atelier_reading_build(
        footage_tab,
        atelier_opening,
        formulary_video,
        formulary_audio,
    ))
}

pub(super) fn atelier_set_run(
    atelier_work: &mut AtelierSession,
    atelier_tab: [u8; 16],
    atelier_track_opening: u64,
    atelier_track_index: u32,
    atelier_track_selection: bool,
) -> Result<AtelierTrackAnswer, AtelierRefusal> {
    if !AtelierEntrance.atelier_kind_read(atelier_work, atelier_tab) {
        return Err(AtelierRefusal::AtelierRefusalAbsence);
    }
    let (formulary_video, formulary_audio) =
        AtelierEntrance.atelier_rule_read(atelier_work, atelier_tab)?;
    if hold::atelier_stall_read(&atelier_work.atelier_rack, atelier_tab).is_none() {
        return Err(AtelierRefusal::AtelierRefusalAbsence);
    }
    let footage_selection_seed = {
        let Some((atelier_opening, footage_tab)) = AtelierEntrance
            .atelier_source_read(&atelier_work.atelier_rack.atelier_stall_list, atelier_tab)
        else {
            return Err(AtelierRefusal::AtelierRefusalStaleness);
        };
        if atelier_opening != atelier_track_opening {
            return Err(AtelierRefusal::AtelierRefusalStaleness);
        }
        let Some(footage_track) = footage_tab
            .footage_tab_tracks
            .iter()
            .find(|footage_track| footage_track.footage_track_index == atelier_track_index)
        else {
            return Err(AtelierRefusal::AtelierRefusalAbsence);
        };
        let formulary_rule = atelier_rule_select(
            footage_track.footage_track_stream,
            formulary_video,
            formulary_audio,
        );
        if atelier_track_selection && formulary_rule.formulary_rule_exclusion {
            return Ok(AtelierTrackAnswer::AtelierTrackRejection(
                AtelierTrackReason::AtelierTrackExclusion,
            ));
        }
        atelier_seed_read(
            &footage_tab.footage_tab_tracks,
            formulary_video,
            formulary_audio,
        )
    };
    let footage_reply = AtelierEntrance.atelier_selection_apply(
        atelier_work,
        atelier_tab,
        FootageSelectionOrder {
            footage_selection_opening: atelier_track_opening,
            footage_selection_action: Some(FootageSelection {
                footage_selection_index: atelier_track_index,
                footage_selection_presence: atelier_track_selection,
                footage_selection_seed: footage_selection_seed,
            }),
        },
    );
    atelier_answer_read(atelier_work, atelier_tab, footage_reply)
}

pub(super) fn atelier_reset_run(
    atelier_work: &mut AtelierSession,
    atelier_tab: [u8; 16],
    atelier_track_opening: u64,
) -> Result<AtelierTrackAnswer, AtelierRefusal> {
    if !AtelierEntrance.atelier_kind_read(atelier_work, atelier_tab) {
        return Err(AtelierRefusal::AtelierRefusalAbsence);
    }
    if hold::atelier_stall_read(&atelier_work.atelier_rack, atelier_tab).is_none() {
        return Err(AtelierRefusal::AtelierRefusalAbsence);
    }
    let Some((atelier_opening, _)) = AtelierEntrance
        .atelier_source_read(&atelier_work.atelier_rack.atelier_stall_list, atelier_tab)
    else {
        return Err(AtelierRefusal::AtelierRefusalStaleness);
    };
    if atelier_opening != atelier_track_opening {
        return Err(AtelierRefusal::AtelierRefusalStaleness);
    }
    let footage_reply = AtelierEntrance.atelier_selection_apply(
        atelier_work,
        atelier_tab,
        FootageSelectionOrder {
            footage_selection_opening: atelier_track_opening,
            footage_selection_action: None,
        },
    );
    atelier_answer_read(atelier_work, atelier_tab, footage_reply)
}

pub(super) fn atelier_default_read(atelier_kind: QuireKind) -> &'static str {
    match atelier_kind {
        QuireKind::QuireKindDivision => "Split (default)",
        QuireKind::QuireKindMerger | QuireKind::QuireKindEdit | QuireKind::QuireKindAudio => {
            "Merge (default)"
        }
        _ => "General - H.264 Balanced",
    }
}

pub(super) fn atelier_mode_read(atelier_kind: QuireKind) -> FormularyMode {
    match atelier_kind {
        QuireKind::QuireKindEdit => FormularyMode::FormularyEditMode,
        QuireKind::QuireKindAudio => FormularyMode::FormularyAudioMode,
        _ => FormularyMode::FormularyGeneralMode,
    }
}

pub(super) fn atelier_channel_select(
    lading_snapshot: &LadingSnapshot,
    lading_selection: &LadingSelection,
    lading_preview: Option<&str>,
    atelier_gesture: SortieGesture,
) -> Vec<(String, [u8; 16])> {
    match atelier_gesture {
        SortieGesture::SortieGestureTotality => lading_snapshot
            .lading_snapshot_entries
            .iter()
            .map(|lading_entry| {
                (
                    lading_entry.lading_entry_path.clone(),
                    lading_entry.lading_entry_batch,
                )
            })
            .collect(),
        SortieGesture::SortieGestureExecution => {
            let lading_item = lading_preview
                .and_then(|lading_path| {
                    lading_snapshot
                        .lading_snapshot_entries
                        .iter()
                        .find(|lading_entry| lading_entry.lading_entry_path == lading_path)
                })
                .or_else(|| {
                    lading_selection
                        .lading_selection
                        .first()
                        .and_then(|&lading_number| {
                            lading_snapshot
                                .lading_snapshot_entries
                                .iter()
                                .find(|lading_entry| {
                                    lading_entry.lading_entry_number == lading_number
                                })
                        })
                });
            lading_item
                .map(|lading_entry| {
                    alloc::vec![(
                        lading_entry.lading_entry_path.clone(),
                        lading_entry.lading_entry_batch,
                    )]
                })
                .unwrap_or_default()
        }
        SortieGesture::SortieGestureList => {
            let mut atelier_items: Vec<(String, [u8; 16])> = lading_snapshot
                .lading_snapshot_entries
                .iter()
                .filter(|lading_entry| {
                    lading_selection
                        .lading_selection
                        .contains(&lading_entry.lading_entry_number)
                })
                .map(|lading_entry| {
                    (
                        lading_entry.lading_entry_path.clone(),
                        lading_entry.lading_entry_batch,
                    )
                })
                .collect();
            if atelier_items.is_empty()
                && let Some(lading_entry) = lading_preview.and_then(|lading_path| {
                    lading_snapshot
                        .lading_snapshot_entries
                        .iter()
                        .find(|lading_entry| lading_entry.lading_entry_path == lading_path)
                })
            {
                atelier_items.push((
                    lading_entry.lading_entry_path.clone(),
                    lading_entry.lading_entry_batch,
                ));
            }
            atelier_items
        }
    }
}
