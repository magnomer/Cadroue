use alloc::{string::String, vec::Vec};

use super::intent::{WharfAudioIntent, WharfColorIntent, WharfCrop, WharfDossier, WharfFixIntent};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfKind {
    WharfKindDivision,
    WharfKindEdit,
    WharfKindFix,
    WharfKindAudio,
    WharfKindConversion,
    WharfKindCombination,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WharfMoment {
    pub wharf_moment_ticks: i64,
    pub wharf_moment_offset: i16,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfState {
    #[default]
    WharfPendingState,
    WharfStateRunning,
    WharfStateCompletion,
    WharfStateFailure,
    WharfUnresolvedState,
    WharfPartialState,
    WharfStateBlockage,
    WharfStateCancellation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfStage {
    #[default]
    WharfStageAbsence,
    WharfStageEncoding,
    WharfStageExtract,
    WharfStageAnalysis,
    WharfStageTreatment,
    WharfMultiplexingStage,
    WharfStageDuplicate,
    WharfStageVerification,
    WharfStageRepair,
    WharfUnalteredStage,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfTarget {
    pub wharf_target_base: String,
    pub wharf_target_extension: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfAudioTrack {
    pub wharf_track_sample: Option<u32>,
    pub wharf_track_channel: Option<u32>,
    pub wharf_track_layout: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WharfSource {
    pub wharf_source_path: String,
    pub wharf_source_video: bool,
    pub wharf_source_width: Option<u32>,
    pub wharf_source_height: Option<u32>,
    pub wharf_source_rate: Option<f64>,
    pub wharf_source_pixel: String,
    pub wharf_source_audio: bool,
    pub wharf_source_sample: Option<u32>,
    pub wharf_source_channel: Option<u32>,
    pub wharf_source_layout: Option<String>,
    pub wharf_source_track: Vec<WharfAudioTrack>,
    pub wharf_source_duration: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WharfPiece {
    pub wharf_piece_origin: u128,
    pub wharf_piece_end: u128,
    pub wharf_piece_concealment: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfFolderSelection {
    pub wharf_folder_subfolder: String,
    pub wharf_folder_sibling: String,
    pub wharf_folder_custom: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfEncodingStream {
    pub wharf_stream_selection: String,
    pub wharf_stream_mode: String,
    pub wharf_stream_encoder: String,
    pub wharf_stream_rate: String,
    pub wharf_stream_quality: String,
    pub wharf_stream_speed: String,
    pub wharf_stream_extras: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfEncodingVideo {
    pub wharf_video_stream: WharfEncodingStream,
    pub wharf_video_size: String,
    pub wharf_reactive_sizing: bool,
    pub wharf_video_fps: String,
    pub wharf_video_pixel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfEncodingAudio {
    pub wharf_audio_stream: WharfEncodingStream,
    pub wharf_audio_sample: String,
    pub wharf_audio_channels: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfEncoding {
    pub wharf_encoding_pattern: String,
    pub wharf_encoding_container: String,
    pub wharf_encoding_extension: String,
    pub wharf_encoding_location: String,
    pub wharf_encoding_folder: String,
    pub wharf_encoding_video: WharfEncodingVideo,
    pub wharf_encoding_audio: WharfEncodingAudio,
    pub wharf_encoding_profile: String,
    pub wharf_encoding_collision: String,
    pub wharf_encoding_suffix: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfProfile {
    pub wharf_profile_name: String,
    pub wharf_profile_encoding: WharfEncoding,
    pub wharf_profile_folders: WharfFolderSelection,
    pub wharf_output_suffix: String,
    pub wharf_source_suffix: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfPresence {
    #[default]
    WharfPresenceAbsence,
    WharfPresenceExistence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WharfRatio {
    pub wharf_ratio_numerator: u32,
    pub wharf_ratio_denominator: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfSize {
    #[default]
    WharfSizeAbsence,
    WharfSizeFraction,
    WharfSizeDimensions {
        wharf_size_width: u32,
        wharf_size_height: u32,
    },
    WharfSizeMultiplicity {
        wharf_size_width: Option<u32>,
        wharf_size_height: Option<u32>,
    },
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfMedia {
    pub wharf_media_duration: Option<u128>,
    pub wharf_media_video: WharfPresence,
    pub wharf_media_audio: WharfPresence,
    pub wharf_media_size: WharfSize,
    pub wharf_media_origin: Option<i64>,
    pub wharf_media_coding: Option<String>,
    pub wharf_audio_coding: Option<String>,
    pub wharf_media_bitrate: Option<u64>,
    pub wharf_media_rate: Option<WharfRatio>,
    pub wharf_media_samplerate: Option<u32>,
    pub wharf_media_pixel: Option<String>,
    pub wharf_media_range: Option<String>,
    pub wharf_media_aspect: Option<WharfRatio>,
    pub wharf_media_rotation: Option<i32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WharfRunTime {
    pub wharf_start_time: Option<WharfMoment>,
    pub wharf_finish_time: Option<WharfMoment>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WharfRunState {
    pub wharf_run_time: WharfRunTime,
    pub wharf_run_bytes: Option<i64>,
    pub wharf_run_media: Option<WharfMedia>,
    pub wharf_run_stage: WharfStage,
    pub wharf_state: WharfState,
    pub wharf_run_message: String,
    pub wharf_run_fraction: f64,
    pub wharf_run_code: Option<i32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfStream {
    WharfStreamVideo,
    WharfStreamAudio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WharfTrack {
    pub wharf_track_index: u32,
    pub wharf_track_stream: WharfStream,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfItem {
    pub wharf_identity: [u8; 16],
    pub wharf_batch: [u8; 16],
    pub wharf_kind: WharfKind,
    pub wharf_source: String,
    pub wharf_origin: i64,
    pub wharf_end: i64,
    pub wharf_output_name: String,
    pub wharf_output_path: String,
    pub wharf_output: WharfEncoding,
    pub wharf_crop: WharfCrop,
    pub wharf_video: WharfColorIntent,
    pub wharf_audio: WharfAudioIntent,
    pub wharf_merge_sources: Vec<String>,
    pub wharf_dossiers: Vec<WharfDossier>,
    pub wharf_fix: WharfFixIntent,
    pub wharf_time: WharfMoment,
    pub wharf_source_bytes: Option<i64>,
    pub wharf_merge_bytes: Vec<i64>,
    pub wharf_source_media: Option<WharfMedia>,
    pub wharf_run_state: WharfRunState,
    pub wharf_tracks: Option<Vec<WharfTrack>>,
}
