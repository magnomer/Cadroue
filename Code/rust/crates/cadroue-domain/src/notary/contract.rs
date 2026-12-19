use alloc::{boxed::Box, string::String, vec::Vec};

pub const NOTARY_SECOND_SCALE: f64 = 1e-9;
pub const NOTARY_MICROSECOND_SCALE: f64 = 1_000_000.0;
pub const NOTARY_NANOSECOND_SCALE: f64 = 1_000_000_000.0;

#[derive(Debug, PartialEq)]
pub struct NotarySource {
    pub notary_source_path: String,
}

#[derive(Debug, PartialEq)]
pub struct NotaryObservation {
    pub notary_observation_container: NotarySpanTiming,
    pub notary_observation_bitrate: Option<u64>,
    pub notary_observation_streams: Vec<NotaryStreamObservation>,
}

#[derive(Debug, PartialEq)]
pub struct NotarySpanTiming {
    pub notary_span_origin: Option<i64>,
    pub notary_span_duration: Option<i64>,
}

#[derive(Debug, PartialEq)]
pub struct NotaryStreamObservation {
    pub notary_stream_index: u32,
    pub notary_stream_kind: NotaryStream,
    pub notary_stream_timing: NotaryStreamTiming,
    pub notary_stream_video: Option<NotaryVideoObservation>,
    pub notary_stream_audio: Option<NotaryAudioObservation>,
}

#[derive(Debug, PartialEq)]
pub struct NotaryStreamTiming {
    pub notary_timing_base: Option<NotaryRatio>,
    pub notary_timing_origin: Option<i64>,
    pub notary_timing_duration: Option<i64>,
    pub notary_timing_decimal: Option<NotarySpanTiming>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotaryRatio {
    pub notary_rational_numerator: u32,
    pub notary_rational_denominator: u32,
}

#[derive(Debug, PartialEq)]
pub struct NotaryVideoObservation {
    pub notary_video_width: Option<u32>,
    pub notary_video_height: Option<u32>,
    pub notary_video_aspect: Option<NotaryRatio>,
    pub notary_video_rate: Option<NotaryRatio>,
    pub notary_video_encoding: Option<String>,
    pub notary_video_pixel: Option<String>,
    pub notary_video_range: Option<String>,
    pub notary_video_rotation: Option<i32>,
}

#[derive(Debug, PartialEq)]
pub struct NotaryAudioObservation {
    pub notary_audio_rate: Option<u32>,
    pub notary_audio_channel: Option<u32>,
    pub notary_audio_layout: Option<String>,
    pub notary_audio_encoding: Option<String>,
}

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotaryStream {
    NotaryStreamVideo,
    NotaryStreamAudio,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotarySummary {
    pub notary_summary_duration: Option<u128>,
    pub notary_summary_video: NotaryPresence,
    pub notary_summary_audio: NotaryPresence,
    pub notary_summary_size: NotarySize,
    pub notary_summary_origin: Option<i64>,
    pub notary_summary_coding: Option<String>,
    pub notary_audio_coding: Option<String>,
    pub notary_summary_bitrate: Option<u64>,
    pub notary_summary_rate: Option<NotaryRatio>,
    pub notary_summary_samplerate: Option<u32>,
    pub notary_summary_pixel: Option<String>,
    pub notary_summary_range: Option<String>,
    pub notary_summary_aspect: Option<NotaryRatio>,
    pub notary_summary_rotation: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotaryPresence {
    NotaryPresenceExistence,
    NotaryPresenceAbsence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotarySize {
    NotarySizeDimensions {
        notary_size_width: u32,
        notary_size_height: u32,
    },
    NotarySizeFraction,
    NotarySizeMultiplicity {
        notary_size_width: Option<u32>,
        notary_size_height: Option<u32>,
    },
    NotarySizeAbsence,
}

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotaryVerdict {
    NotaryDurationFault,
    NotaryStreamFault,
    NotaryTimingFault,
    NotaryWidthFault,
    NotaryHeightFault,
    NotaryAspectFault,
    NotaryRateFault(NotaryStream),
    NotaryChannelFault,
    NotaryEncodingFault(NotaryStream),
}

#[derive(Debug, PartialEq)]
pub enum NotaryRefusal {
    NotaryRefusalInvocation(NotaryDiagnostic),
    NotaryRefusalUnavailability(NotaryDiagnostic),
    NotaryRefusalMedia(NotaryDiagnostic),
    NotaryRefusalResponse(NotaryDiagnostic),
    NotaryRefusalLimit(NotaryDiagnostic),
    NotaryRefusalTimeout(NotaryDiagnostic),
    NotaryRefusalCancellation(NotaryDiagnostic),
    NotaryRefusalCleanup(NotaryCleanup),
}

#[derive(Debug, PartialEq)]
pub struct NotaryCleanup {
    pub notary_cleanup_initiator: Box<NotaryRefusal>,
    pub notary_cleanup_diagnostic: NotaryDiagnostic,
}

#[derive(Debug, PartialEq)]
pub struct NotaryDiagnostic {
    pub notary_diagnostic_stream: Option<u32>,
    pub notary_diagnostic_field: Option<String>,
    pub notary_diagnostic_detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotaryAnchor {
    pub notary_anchor_presentation: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotarySpanReading {
    pub notary_span_anchors: Vec<NotaryAnchor>,
    pub notary_span_packets: u64,
    pub notary_span_keyframes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotarySample {
    pub notary_sample_origin: Option<f64>,
    pub notary_sample_length: f64,
    pub notary_sample_damage: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotaryFrameTiming {
    pub notary_frame_slice: u64,
    pub notary_frame_timeout: u64,
    pub notary_frame_drain: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotaryFrameOrder<'frame> {
    pub notary_frame_encoder: &'frame str,
    pub notary_frame_source: &'frame str,
    pub notary_frame_cursor: f64,
    pub notary_frame_region: Option<(f64, f64)>,
    pub notary_frame_timing: NotaryFrameTiming,
}

pub trait NotaryFramePort: Send + Sync {
    fn notary_frame_read(
        &self,
        notary_frame_order: &NotaryFrameOrder<'_>,
        notary_frame_output: &mut dyn FnMut(&[u8]),
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> bool;
}

pub trait NotaryAcquisitionPort: Send + Sync {
    fn notary_observation_read(
        &self,
        notary_probe: &str,
        notary_source: NotarySource,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<NotaryObservation, NotaryRefusal>;
}

pub trait NotaryAnchorPort: Send + Sync {
    fn notary_span_scan(
        &self,
        notary_probe: &str,
        notary_source: NotarySource,
        notary_origin: i64,
        notary_end: i64,
        notary_container_origin: i64,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<NotarySpanReading, NotaryRefusal>;

    fn notary_damage_scan(
        &self,
        notary_probe: &str,
        notary_source: NotarySource,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<Vec<NotarySample>, NotaryRefusal>;
}

pub trait NotaryContract {
    fn notary_summary_resolve(
        notary_observation: NotaryObservation,
    ) -> Result<NotarySummary, NotaryVerdict>;
}
