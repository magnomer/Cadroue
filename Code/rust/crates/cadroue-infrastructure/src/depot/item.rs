use super::representation::*;
use alloc::{vec, vec::Vec};
use cadroue_domain::notary::contract::{NotaryPresence, NotaryRatio, NotarySize, NotarySummary};
use cadroue_domain::waybill::contract::{
    FramerEdges, FramerFlip, FramerIntent, FramerRotation, WaybillEncoding, WaybillEncodingAudio,
    WaybillEncodingStream, WaybillEncodingVideo, WaybillItem, WaybillKind, WaybillMoment,
    WaybillRunState, WaybillRunTime, WaybillStage, WaybillState, WaybillStream, WaybillTrack,
};
use serde_json::Value;

depot_record_build!(
    depot_ratio_format,
    depot_ratio_parse,
    NotaryRatio {
        notary_rational_numerator: scalar,
        notary_rational_denominator: scalar,
    }
);

depot_variant_build!(
    depot_presence_format,
    depot_presence_parse,
    NotaryPresence,
    [NotaryPresenceExistence, NotaryPresenceAbsence,]
);

fn depot_size_format(depot_item: &NotarySize) -> Option<Value> {
    Some(Value::Array(match depot_item {
        NotarySize::NotarySizeDimensions {
            notary_size_width,
            notary_size_height,
        } => vec![
            "NotarySizeDimensions".into(),
            depot_scalar_format(notary_size_width)?,
            depot_scalar_format(notary_size_height)?,
        ],
        NotarySize::NotarySizeFraction => vec!["NotarySizeFraction".into()],
        NotarySize::NotarySizeMultiplicity {
            notary_size_width,
            notary_size_height,
        } => vec![
            "NotarySizeMultiplicity".into(),
            depot_option_format(notary_size_width, depot_scalar_format)?,
            depot_option_format(notary_size_height, depot_scalar_format)?,
        ],
        NotarySize::NotarySizeAbsence => vec!["NotarySizeAbsence".into()],
    }))
}

fn depot_size_parse(depot_value: Value) -> Option<NotarySize> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = match depot_list.next()?.as_str()? {
        "NotarySizeDimensions" => NotarySize::NotarySizeDimensions {
            notary_size_width: depot_scalar_parse(depot_list.next()?)?,
            notary_size_height: depot_scalar_parse(depot_list.next()?)?,
        },
        "NotarySizeFraction" => NotarySize::NotarySizeFraction,
        "NotarySizeMultiplicity" => NotarySize::NotarySizeMultiplicity {
            notary_size_width: depot_option_parse(depot_list.next()?, depot_scalar_parse)?,
            notary_size_height: depot_option_parse(depot_list.next()?, depot_scalar_parse)?,
        },
        "NotarySizeAbsence" => NotarySize::NotarySizeAbsence,
        _ => return None,
    };
    depot_list.next().is_none().then_some(depot_item)
}

depot_record_build!(depot_summary_format, depot_summary_parse, NotarySummary {
    notary_summary_duration: option_duration,
    notary_summary_video: (depot_presence_format, depot_presence_parse),
    notary_summary_audio: (depot_presence_format, depot_presence_parse),
    notary_summary_size: (depot_size_format, depot_size_parse),
    notary_summary_origin: option_scalar,
    notary_summary_coding: option_scalar,
    notary_audio_coding: option_scalar,
    notary_summary_bitrate: option_scalar,
    notary_summary_rate: (option: depot_ratio_format, depot_ratio_parse),
    notary_summary_samplerate: option_scalar,
    notary_summary_pixel: option_scalar,
    notary_summary_range: option_scalar,
    notary_summary_aspect: (option: depot_ratio_format, depot_ratio_parse),
    notary_summary_rotation: option_scalar,
});

depot_record_build!(
    depot_edge_format,
    depot_edge_parse,
    FramerEdges {
        framer_left_edge: scalar,
        framer_top_edge: scalar,
        framer_right_edge: scalar,
        framer_bottom_edge: scalar,
    }
);

depot_variant_build!(
    depot_rotation_format,
    depot_rotation_parse,
    FramerRotation,
    [
        FramerRotationAbsence,
        FramerClockwiseRotation,
        FramerRotationHalf,
        FramerCounterclockwiseRotation,
    ]
);

depot_record_build!(
    depot_flip_format,
    depot_flip_parse,
    FramerFlip {
        framer_horizontal_flip: scalar,
        framer_vertical_flip: scalar,
    }
);

depot_record_build!(
    depot_crop_format,
    depot_crop_parse,
    FramerIntent {
        framer_intent_edges: (depot_edge_format, depot_edge_parse),
        framer_intent_rotation: (depot_rotation_format, depot_rotation_parse),
        framer_intent_flip: (depot_flip_format, depot_flip_parse),
    }
);

depot_record_build!(
    depot_codec_format,
    depot_codec_parse,
    WaybillEncodingStream {
        waybill_stream_selection: scalar,
        waybill_stream_mode: scalar,
        waybill_stream_encoder: scalar,
        waybill_stream_rate: scalar,
        waybill_stream_quality: scalar,
        waybill_stream_speed: scalar,
        waybill_stream_extras: list_scalar,
    }
);

depot_record_build!(
    depot_video_format,
    depot_video_parse,
    WaybillEncodingVideo {
        waybill_video_stream: (depot_codec_format, depot_codec_parse),
        waybill_video_size: scalar,
        waybill_reactive_sizing: scalar,
        waybill_video_fps: scalar,
        waybill_video_pixel: scalar,
    }
);

depot_record_build!(
    depot_audio_format,
    depot_audio_parse,
    WaybillEncodingAudio {
        waybill_audio_stream: (depot_codec_format, depot_codec_parse),
        waybill_audio_sample: scalar,
        waybill_audio_channels: scalar,
    }
);

depot_record_build!(
    depot_encoding_format,
    depot_encoding_parse,
    WaybillEncoding {
        waybill_encoding_pattern: scalar,
        waybill_encoding_container: scalar,
        waybill_encoding_extension: scalar,
        waybill_encoding_location: scalar,
        waybill_encoding_folder: scalar,
        waybill_encoding_video: (depot_video_format, depot_video_parse),
        waybill_encoding_audio: (depot_audio_format, depot_audio_parse),
        waybill_encoding_profile: scalar,
        waybill_encoding_collision: scalar,
        waybill_encoding_suffix: scalar,
    }
);

depot_variant_build!(
    depot_kind_format,
    depot_kind_parse,
    WaybillKind,
    [
        WaybillKindDivision,
        WaybillKindEdit,
        WaybillKindFix,
        WaybillKindAudio,
        WaybillKindConversion,
        WaybillKindCombination,
    ]
);

depot_record_build!(pub(super) depot_moment_format, depot_moment_parse, WaybillMoment {
    waybill_moment_ticks: scalar,
    waybill_moment_offset: scalar,
});

depot_variant_build!(
    depot_state_format,
    depot_state_parse,
    WaybillState,
    [
        WaybillPendingState,
        WaybillStateRunning,
        WaybillStateCompletion,
        WaybillStateFailure,
        WaybillUnresolvedState,
        WaybillPartialState,
        WaybillStateBlockage,
        WaybillStateCancellation,
    ]
);

depot_variant_build!(
    depot_stage_format,
    depot_stage_parse,
    WaybillStage,
    [
        WaybillStageAbsence,
        WaybillStageEncoding,
        WaybillStageExtract,
        WaybillStageAnalysis,
        WaybillStageTreatment,
        WaybillMultiplexingStage,
        WaybillStageDuplicate,
        WaybillStageVerification,
        WaybillStageRepair,
        WaybillUnalteredStage,
    ]
);

depot_record_build!(depot_time_format, depot_time_parse, WaybillRunTime {
    waybill_start_time: (option: depot_moment_format, depot_moment_parse),
    waybill_finish_time: (option: depot_moment_format, depot_moment_parse),
});

depot_record_build!(depot_run_format, depot_run_parse, WaybillRunState {
    waybill_run_time: (depot_time_format, depot_time_parse),
    waybill_run_bytes: option_scalar,
    waybill_run_media: (option: depot_summary_format, depot_summary_parse),
    waybill_run_stage: (depot_stage_format, depot_stage_parse),
    waybill_state: (depot_state_format, depot_state_parse),
    waybill_run_message: scalar,
    waybill_run_fraction: float,
    waybill_run_code: option_scalar,
});

depot_variant_build!(
    depot_stream_format,
    depot_stream_parse,
    WaybillStream,
    [WaybillStreamVideo, WaybillStreamAudio,]
);

depot_record_build!(
    depot_track_format,
    depot_track_parse,
    WaybillTrack {
        waybill_track_index: scalar,
        waybill_track_stream: (depot_stream_format, depot_stream_parse),
    }
);

fn depot_tracks_format(depot_item: &Option<Vec<WaybillTrack>>) -> Option<Value> {
    depot_option_format(depot_item, |depot_tracks| {
        depot_list_format(depot_tracks, depot_track_format)
    })
}

fn depot_tracks_parse(depot_value: Value) -> Option<Option<Vec<WaybillTrack>>> {
    let depot_tracks = match depot_value {
        Value::Null => return Some(None),
        depot_value => depot_list_parse(depot_value, depot_track_parse)?,
    };
    if depot_tracks.is_empty()
        || depot_tracks.windows(2).any(|depot_pair| {
            matches!(depot_pair, [depot_prior_track, depot_next_track]
                if depot_prior_track.waybill_track_index >= depot_next_track.waybill_track_index)
        })
    {
        return None;
    }
    Some(Some(depot_tracks))
}

pub(super) fn depot_item_format(depot_item: &WaybillItem) -> Option<Value> {
    Some(Value::Array(vec![
        depot_scalar_format(&depot_item.waybill_identity)?,
        depot_scalar_format(&depot_item.waybill_batch)?,
        depot_kind_format(&depot_item.waybill_kind)?,
        depot_scalar_format(&depot_item.waybill_source)?,
        depot_scalar_format(&depot_item.waybill_origin)?,
        depot_scalar_format(&depot_item.waybill_end)?,
        depot_scalar_format(&depot_item.waybill_output_name)?,
        depot_scalar_format(&depot_item.waybill_output_path)?,
        depot_encoding_format(&depot_item.waybill_output)?,
        depot_crop_format(&depot_item.waybill_crop)?,
        super::color::depot_intent_format(&depot_item.waybill_video)?,
        super::audio::depot_intent_format(&depot_item.waybill_audio)?,
        depot_list_format(&depot_item.waybill_merge_sources, depot_scalar_format)?,
        depot_list_format(
            &depot_item.waybill_dossiers,
            super::dossier::depot_finding_format,
        )?,
        super::dossier::depot_intent_format(&depot_item.waybill_fix)?,
        depot_moment_format(&depot_item.waybill_time)?,
        depot_option_format(&depot_item.waybill_source_bytes, depot_scalar_format)?,
        depot_list_format(&depot_item.waybill_merge_bytes, depot_scalar_format)?,
        depot_option_format(&depot_item.waybill_source_media, depot_summary_format)?,
        depot_run_format(&depot_item.waybill_run_state)?,
        depot_tracks_format(&depot_item.waybill_tracks)?,
    ]))
}

pub(super) fn depot_item_parse(depot_value: Value) -> Option<WaybillItem> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = WaybillItem {
        waybill_identity: depot_scalar_parse(depot_list.next()?)?,
        waybill_batch: depot_scalar_parse(depot_list.next()?)?,
        waybill_kind: depot_kind_parse(depot_list.next()?)?,
        waybill_source: depot_scalar_parse(depot_list.next()?)?,
        waybill_origin: depot_scalar_parse(depot_list.next()?)?,
        waybill_end: depot_scalar_parse(depot_list.next()?)?,
        waybill_output_name: depot_scalar_parse(depot_list.next()?)?,
        waybill_output_path: depot_scalar_parse(depot_list.next()?)?,
        waybill_output: depot_encoding_parse(depot_list.next()?)?,
        waybill_crop: depot_crop_parse(depot_list.next()?)?,
        waybill_video: super::color::depot_intent_parse(depot_list.next()?)?,
        waybill_audio: super::audio::depot_intent_parse(depot_list.next()?)?,
        waybill_merge_sources: depot_list_parse(depot_list.next()?, depot_scalar_parse)?,
        waybill_dossiers: depot_list_parse(
            depot_list.next()?,
            super::dossier::depot_finding_parse,
        )?,
        waybill_fix: super::dossier::depot_intent_parse(depot_list.next()?)?,
        waybill_time: depot_moment_parse(depot_list.next()?)?,
        waybill_source_bytes: depot_option_parse(depot_list.next()?, depot_scalar_parse)?,
        waybill_merge_bytes: depot_list_parse(depot_list.next()?, depot_scalar_parse)?,
        waybill_source_media: depot_option_parse(depot_list.next()?, depot_summary_parse)?,
        waybill_run_state: depot_run_parse(depot_list.next()?)?,
        waybill_tracks: depot_tracks_parse(depot_list.next()?)?,
    };
    depot_list.next().is_none().then_some(depot_item)
}
