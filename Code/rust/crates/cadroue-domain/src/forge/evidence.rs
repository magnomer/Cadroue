use alloc::{string::String, vec::Vec};

use crate::forge::contract::job_process::JobProcessOpening;
use crate::outfitter::contract::{
    OutfitterAudioEvidence, OutfitterInclusion, OutfitterMode, OutfitterVideoEvidence,
};
use crate::waybill::contract::{
    AcousticianEntry, ColoristEffects, FramerEdges, WaybillItem, WaybillKind, WaybillStream,
    WaybillTrack, WaybillVideoProjection,
};

use super::ForgeDisposition;
use super::forge_video;

pub(super) struct ForgeVideoEvidence {
    pub(super) forge_video_disposition: ForgeDisposition,
    pub(super) forge_video_pass: i32,
    pub(super) forge_video_evidence: OutfitterVideoEvidence,
    pub(super) forge_fps_source: bool,
    pub(super) forge_video_effects: ColoristEffects,
    pub(super) forge_video_edges: FramerEdges,
    pub(super) forge_video_scale: Option<(i64, i64)>,
}

pub(super) struct ForgeAudioEvidence {
    pub(super) forge_audio_disposition: ForgeDisposition,
    pub(super) forge_audio_evidence: OutfitterAudioEvidence,
    pub(super) forge_audio_entirety: bool,
    pub(super) forge_sample_source: bool,
    pub(super) forge_channels_source: bool,
}

pub(super) struct ForgeEvidence {
    pub(super) forge_evidence_video: ForgeVideoEvidence,
    pub(super) forge_evidence_audio: ForgeAudioEvidence,
    pub(super) forge_evidence_tracks: Option<Vec<WaybillTrack>>,
    pub(super) forge_evidence_chain: Vec<AcousticianEntry>,
    pub(super) forge_evidence_pass: Option<usize>,
    pub(super) forge_evidence_muxer: String,
}

pub(super) fn forge_inclusion_read(
    forge_tracks: &[WaybillTrack],
    forge_stream: WaybillStream,
) -> OutfitterInclusion {
    if forge_tracks
        .iter()
        .any(|forge_track| forge_track.waybill_track_stream == forge_stream)
    {
        OutfitterInclusion::OutfitterInclusionPresence
    } else {
        OutfitterInclusion::OutfitterInclusionAbsence
    }
}

pub(super) fn forge_tracks_read(
    forge_tracks: &[WaybillTrack],
    forge_video_disposition: ForgeDisposition,
    forge_audio_disposition: ForgeDisposition,
) -> Vec<WaybillTrack> {
    forge_tracks
        .iter()
        .copied()
        .filter(|forge_track| match forge_track.waybill_track_stream {
            WaybillStream::WaybillStreamVideo => {
                forge_video_disposition != ForgeDisposition::ForgeExclusion
            }
            WaybillStream::WaybillStreamAudio => {
                forge_audio_disposition != ForgeDisposition::ForgeExclusion
            }
        })
        .collect()
}

pub(super) fn forge_opening_read(
    forge_item: &WaybillItem,
    forge_video_disposition: ForgeDisposition,
) -> JobProcessOpening {
    if forge_video_disposition != ForgeDisposition::ForgeCopying {
        JobProcessOpening::JobOpeningOrigin
    } else if forge_item.waybill_kind == WaybillKind::WaybillKindDivision {
        JobProcessOpening::JobOpeningRetention
    } else {
        JobProcessOpening::JobOpeningBoundary
    }
}

pub(super) fn forge_disposition_read(
    forge_inclusion: OutfitterInclusion,
    forge_mode: OutfitterMode,
    forge_activity: bool,
) -> ForgeDisposition {
    if forge_inclusion == OutfitterInclusion::OutfitterInclusionAbsence
        || forge_mode == OutfitterMode::OutfitterModeExclusion
    {
        ForgeDisposition::ForgeExclusion
    } else if forge_mode == OutfitterMode::OutfitterModeCopying && !forge_activity {
        ForgeDisposition::ForgeCopying
    } else {
        ForgeDisposition::ForgeEncoding
    }
}

pub(super) fn forge_video_read(
    forge_video_size: &str,
    forge_video_evidence: OutfitterVideoEvidence,
    forge_inclusion: OutfitterInclusion,
    forge_mode: OutfitterMode,
    forge_fps_source: bool,
    forge_size_source: bool,
    forge_projection: WaybillVideoProjection,
) -> ForgeVideoEvidence {
    let forge_video_scale = forge_video::forge_size_read(forge_video_size, forge_size_source);
    let forge_activity = forge_projection.waybill_crop_activity
        || forge_projection.waybill_color_activity
        || forge_video_scale.is_some();
    let forge_video_disposition =
        forge_disposition_read(forge_inclusion, forge_mode, forge_activity);
    let forge_video_pass = match (
        forge_video_disposition,
        &forge_video_evidence.outfitter_video_setting,
    ) {
        (ForgeDisposition::ForgeEncoding, Some(forge_mode))
            if forge_mode.grammarian_mode_pass.get() > 1 =>
        {
            2
        }
        _ => 0,
    };

    ForgeVideoEvidence {
        forge_video_disposition,
        forge_video_pass,
        forge_video_evidence,
        forge_fps_source,
        forge_video_effects: forge_projection.waybill_video_effects,
        forge_video_edges: forge_projection.waybill_video_edges,
        forge_video_scale,
    }
}
