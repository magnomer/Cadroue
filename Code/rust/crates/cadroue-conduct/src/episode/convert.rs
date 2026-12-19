use alloc::vec::Vec;

use cadroue_workbench::cantle::contract::{CantleOutcome, CantleRefusal, CantleSnapshot};
use cadroue_workbench::footage::contract::{FootagePresence, FootageSize, FootageTab};

use crate::episode::contract::{EpisodeSectionSnapshot, EpisodeSnapshot};

pub(super) const fn episode_refusal_convert(cantle_refusal: CantleRefusal) -> u8 {
    match cantle_refusal {
        CantleRefusal::CantleRefusalAbsence => 8,
        CantleRefusal::CantleRefusalUnfamiliarity => 9,
        CantleRefusal::CantleRefusalClosure => 11,
        CantleRefusal::CantleRefusalStaleness => 12,
        CantleRefusal::CantleRefusalRejection => 13,
        CantleRefusal::CantleRefusalOrder => 14,
        CantleRefusal::CantleRefusalDuration => 15,
        CantleRefusal::CantleRefusalOverlap => 16,
        CantleRefusal::CantleRefusalCeiling => 17,
        CantleRefusal::CantleRefusalPast | CantleRefusal::CantleRefusalFuture => 7,
        CantleRefusal::CantleRefusalRevision => 18,
        CantleRefusal::CantleRefusalIdentifier => 19,
        CantleRefusal::CantleRefusalMoment => 10,
    }
}

pub(super) fn episode_reply_write(cantle_result: Result<CantleOutcome, CantleRefusal>) -> u8 {
    match cantle_result {
        Err(cantle_refusal) => episode_refusal_convert(cantle_refusal),
        Ok(cantle_outcome) => match cantle_outcome.cantle_refusal {
            Some(cantle_refusal) => episode_refusal_convert(cantle_refusal),
            None => 1,
        },
    }
}

pub(super) fn episode_sections_build(
    cantle_snapshot: Option<&CantleSnapshot>,
) -> Vec<EpisodeSectionSnapshot> {
    let Some(cantle_snapshot) = cantle_snapshot else {
        return Vec::new();
    };
    cantle_snapshot
        .cantle_current
        .cantle_draft_pieces
        .iter()
        .map(|cantle_piece| {
            let (episode_origin_tail, episode_origin_head) =
                episode_word_split(cantle_piece.cantle_piece_origin);
            let (episode_end_tail, episode_end_head) =
                episode_word_split(cantle_piece.cantle_piece_end);
            EpisodeSectionSnapshot {
                episode_identity: cantle_piece.cantle_piece_identifier,
                episode_name_bytes: cantle_piece.cantle_piece_name.as_ptr(),
                episode_name_length: cantle_piece.cantle_piece_name.len(),
                episode_prefix_bytes: cantle_piece.cantle_piece_prefix.as_ptr(),
                episode_prefix_length: cantle_piece.cantle_piece_prefix.len(),
                episode_suffix_bytes: cantle_piece.cantle_piece_suffix.as_ptr(),
                episode_suffix_length: cantle_piece.cantle_piece_suffix.len(),
                episode_origin_tail,
                episode_origin_head,
                episode_end_tail,
                episode_end_head,
                episode_color: cantle_piece.cantle_piece_color,
                episode_shade: u8::from(cantle_piece.cantle_piece_concealment),
            }
        })
        .collect()
}

fn episode_empty_build(
    episode_verdict: u8,
    episode_sections: &[EpisodeSectionSnapshot],
) -> EpisodeSnapshot {
    EpisodeSnapshot {
        episode_verdict,
        episode_reach_presence: 0,
        episode_reach_tail: 0,
        episode_reach_head: 0,
        episode_facts_presence: 0,
        episode_path_bytes: "".as_ptr(),
        episode_path_length: 0,
        episode_video_presence: 0,
        episode_audio_presence: 0,
        episode_size_kind: 0,
        episode_width: 0,
        episode_height: 0,
        episode_coding_presence: 0,
        episode_coding_bytes: "".as_ptr(),
        episode_coding_length: 0,
        episode_rate_presence: 0,
        episode_rate_numerator: 0,
        episode_rate_denominator: 0,
        episode_samplerate_presence: 0,
        episode_samplerate: 0,
        episode_channel_presence: 0,
        episode_channel: 0,
        episode_anchor_presence: 0,
        episode_anchor: 0,
        episode_undo_availability: 0,
        episode_redo_availability: 0,
        episode_sections: episode_sections.as_ptr(),
        episode_sections_length: 0,
        episode_selection: [].as_ptr(),
        episode_selection_length: 0,
    }
}

pub(super) fn episode_view_build(
    episode_verdict: u8,
    footage_tab: Option<&FootageTab>,
    cantle_snapshot: Option<&CantleSnapshot>,
    episode_sections: &[EpisodeSectionSnapshot],
) -> EpisodeSnapshot {
    let mut episode_snapshot = episode_empty_build(episode_verdict, episode_sections);
    let Some(footage_tab) = footage_tab else {
        return episode_snapshot;
    };
    let episode_edit_permission = !footage_tab.footage_tab_restriction;
    episode_snapshot.episode_sections_length = episode_sections.len();
    if let Some(cantle_snapshot) = cantle_snapshot {
        let (episode_tail, episode_head) =
            episode_word_split(cantle_snapshot.cantle_current.cantle_draft_duration);
        episode_snapshot.episode_reach_presence = 1;
        episode_snapshot.episode_reach_tail = episode_tail;
        episode_snapshot.episode_reach_head = episode_head;
        episode_snapshot.episode_anchor_presence =
            u8::from(cantle_snapshot.cantle_anchor.is_some());
        episode_snapshot.episode_anchor = cantle_snapshot.cantle_anchor.unwrap_or(0);
        episode_snapshot.episode_undo_availability =
            u8::from(episode_edit_permission && cantle_snapshot.cantle_past);
        episode_snapshot.episode_redo_availability =
            u8::from(episode_edit_permission && cantle_snapshot.cantle_future);
        episode_snapshot.episode_selection = cantle_snapshot.cantle_selection.as_ptr();
        episode_snapshot.episode_selection_length = cantle_snapshot.cantle_selection.len();
    }
    if let Some((episode_path, footage_observation)) = &footage_tab.footage_tab_facts {
        let (episode_size_kind, episode_width, episode_height) =
            episode_size_convert(footage_observation.footage_observation_size);
        let episode_coding = footage_observation
            .footage_observation_coding
            .as_deref()
            .unwrap_or("");
        let (episode_rate_presence, episode_rate_numerator, episode_rate_denominator) =
            match footage_observation.footage_observation_rate {
                Some((episode_numerator, episode_denominator)) => {
                    (1, episode_numerator, episode_denominator)
                }
                None => (0, 0, 0),
            };
        episode_snapshot.episode_facts_presence = 1;
        episode_snapshot.episode_path_bytes = episode_path.as_ptr();
        episode_snapshot.episode_path_length = episode_path.len();
        episode_snapshot.episode_video_presence =
            episode_presence_convert(footage_observation.footage_observation_video);
        episode_snapshot.episode_audio_presence =
            episode_presence_convert(footage_observation.footage_observation_audio);
        episode_snapshot.episode_size_kind = episode_size_kind;
        episode_snapshot.episode_width = episode_width;
        episode_snapshot.episode_height = episode_height;
        episode_snapshot.episode_coding_presence =
            u8::from(footage_observation.footage_observation_coding.is_some());
        episode_snapshot.episode_coding_bytes = episode_coding.as_ptr();
        episode_snapshot.episode_coding_length = episode_coding.len();
        episode_snapshot.episode_rate_presence = episode_rate_presence;
        episode_snapshot.episode_rate_numerator = episode_rate_numerator;
        episode_snapshot.episode_rate_denominator = episode_rate_denominator;
        episode_snapshot.episode_samplerate_presence =
            u8::from(footage_observation.footage_observation_samplerate.is_some());
        episode_snapshot.episode_samplerate = footage_observation
            .footage_observation_samplerate
            .unwrap_or(0);
        episode_snapshot.episode_channel_presence =
            u8::from(footage_observation.footage_observation_channel.is_some());
        episode_snapshot.episode_channel =
            footage_observation.footage_observation_channel.unwrap_or(0);
    }
    episode_snapshot
}

const fn episode_word_split(episode_value: u128) -> (u64, u64) {
    (episode_value as u64, (episode_value >> 64) as u64)
}

const fn episode_presence_convert(footage_presence: FootagePresence) -> u8 {
    match footage_presence {
        FootagePresence::FootagePresenceAbsence => 0,
        FootagePresence::FootagePresenceExistence => 1,
    }
}

const fn episode_size_convert(footage_size: FootageSize) -> (u8, u32, u32) {
    match footage_size {
        FootageSize::FootageSizeAbsence => (0, 0, 0),
        FootageSize::FootageSizeDimensions {
            footage_size_width,
            footage_size_height,
        } => (1, footage_size_width, footage_size_height),
        FootageSize::FootageSizeFraction => (2, 0, 0),
        FootageSize::FootageSizeMultiplicity => (3, 0, 0),
    }
}
