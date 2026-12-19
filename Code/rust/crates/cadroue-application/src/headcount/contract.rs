use crate::depot::contract::DepotStoredSnapshot;
use alloc::{string::String, vec::Vec};
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HeadcountMoment {
    pub headcount_moment_ticks: i64,
    pub headcount_moment_offset: i16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadcountCondition {
    HeadcountPendingCondition,
    HeadcountConditionRunning,
    HeadcountConditionCompletion,
    HeadcountConditionFailure,
    HeadcountUnresolvedCondition,
    HeadcountPartialCondition,
    HeadcountConditionBlockage,
    HeadcountConditionCancellation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadcountPhase {
    HeadcountPhaseAbsence,
    HeadcountPhaseStartup,
    HeadcountPhaseEncoding,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadcountKind {
    HeadcountKindDivision,
    HeadcountKindEdit,
    HeadcountKindFix,
    HeadcountKindAudio,
    HeadcountKindConversion,
    HeadcountKindCombination,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadcountKeeper {
    HeadcountKeeperAbsence,
    HeadcountKeeperStation,
    HeadcountKeeperSibling,
    HeadcountKeeperStranger,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountLine {
    pub headcount_identity: [u8; 16],
    pub headcount_kind: HeadcountKind,
    pub headcount_tab: String,
    pub headcount_source_tab: [u8; 16],
    pub headcount_name: Option<String>,
    pub headcount_line_destination: String,
    pub headcount_line_runner: Option<[u8; 16]>,
    pub headcount_line_measurement: bool,
    pub headcount_urgency: bool,
    pub headcount_length: f64,
    pub headcount_fraction: f64,
    pub headcount_condition: HeadcountCondition,
    pub headcount_keeper: HeadcountKeeper,
    pub headcount_ratio: Option<f64>,
    pub headcount_stage: bool,
    pub headcount_subject: bool,
    pub headcount_selection: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountFolio {
    pub headcount_name: Option<String>,
    pub headcount_lines: Vec<HeadcountLine>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountSheet {
    pub headcount_batch: [u8; 16],
    pub headcount_opening: Option<HeadcountMoment>,
    pub headcount_input_number: usize,
    pub headcount_completion: bool,
    pub headcount_selection: bool,
    pub headcount_folios: Vec<HeadcountFolio>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeadcountReading {
    pub headcount_reading_activity: bool,
    pub headcount_reading_order: Vec<[u8; 16]>,
    pub headcount_reading_sheets: Vec<HeadcountSheet>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HeadcountFact<Figure> {
    HeadcountFactValue(Figure),
    HeadcountFactMeasurement,
    HeadcountFactAbsence,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HeadcountScale {
    HeadcountScaleMedia(i32, i32),
    HeadcountScaleSetting(String),
    HeadcountScaleSound,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HeadcountRate {
    HeadcountRateMedia(f64),
    HeadcountRateSetting(String),
    HeadcountRateSound,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountSide {
    pub headcount_size: HeadcountFact<i64>,
    pub headcount_scale: HeadcountFact<HeadcountScale>,
    pub headcount_rate: HeadcountFact<HeadcountRate>,
    pub headcount_keyframe: HeadcountFact<f64>,
    pub headcount_duration: HeadcountFact<i64>,
    pub headcount_loudness: HeadcountFact<f64>,
    pub headcount_coding: Option<String>,
    pub headcount_bitrate: Option<i64>,
    pub headcount_samplerate: Option<i32>,
    pub headcount_extension: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountMeter {
    pub headcount_span: Option<i64>,
    pub headcount_speed: Option<f64>,
    pub headcount_ratio: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountEncoding {
    pub headcount_mode: String,
    pub headcount_stream: String,
    pub headcount_conversion: bool,
    pub headcount_encoder: String,
    pub headcount_control: String,
    pub headcount_quality: String,
    pub headcount_speed: Option<String>,
    pub headcount_pixel: String,
    pub headcount_extras: Vec<(String, String)>,
    pub headcount_samplerate: String,
    pub headcount_channels: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeadcountExit {
    pub headcount_exit_code: i32,
    pub headcount_exit_key: String,
    pub headcount_exit_symbol: Option<String>,
    pub headcount_exit_visibility: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountJob {
    pub headcount_source: HeadcountSide,
    pub headcount_output: HeadcountSide,
    pub headcount_sound: bool,
    pub headcount_meter: HeadcountMeter,
    pub headcount_condition: HeadcountCondition,
    pub headcount_phase: HeadcountPhase,
    pub headcount_keeper: HeadcountKeeper,
    pub headcount_message: String,
    pub headcount_exit: Option<HeadcountExit>,
    pub headcount_tab: String,
    pub headcount_sources: Vec<String>,
    pub headcount_destination: String,
    pub headcount_creation: HeadcountMoment,
    pub headcount_onset: Option<HeadcountMoment>,
    pub headcount_terminus: Option<HeadcountMoment>,
    pub headcount_attempt_number: i32,
    pub headcount_urgency: bool,
    pub headcount_video: HeadcountEncoding,
    pub headcount_audio: HeadcountEncoding,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountBatch {
    pub headcount_meter: HeadcountMeter,
    pub headcount_source_total: Option<i64>,
    pub headcount_output_total: Option<i64>,
    pub headcount_sources: Vec<String>,
    pub headcount_outputs: Vec<String>,
    pub headcount_completion_number: usize,
}

use crate::wharf::contract::WharfItem;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeadcountSnapshot {
    pub(super) headcount_entry_list: Vec<HeadcountEntry>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct HeadcountEntry {
    pub(super) headcount_item: WharfItem,
    pub(super) headcount_tab: String,
    pub(super) headcount_source_tab: [u8; 16],
    pub(super) headcount_runner: Option<[u8; 16]>,
    pub(super) headcount_keeper: HeadcountKeeper,
    pub(super) headcount_urgency: bool,
    pub(super) headcount_attempt_number: i32,
    pub(super) headcount_phase: HeadcountPhase,
    pub(super) headcount_merge_seconds: f64,
    pub(super) headcount_source_fact: HeadcountMeasurement,
    pub(super) headcount_output_fact: HeadcountMeasurement,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct HeadcountMeasurement {
    pub(super) headcount_measurement_flag: bool,
    pub(super) headcount_keyframe: Option<f64>,
    pub(super) headcount_loudness: Option<f64>,
}

pub enum HeadcountTarget {
    HeadcountTargetLine([u8; 16]),
    HeadcountTargetBatch([u8; 16]),
}
pub enum HeadcountDetail {
    HeadcountDetailLine([u8; 16], alloc::boxed::Box<HeadcountJob>),
    HeadcountDetailBatch(HeadcountBatch),
}
pub trait HeadcountContract: Send + Sync {
    fn headcount_reading_read(
        &self,
        depot_snapshot: DepotStoredSnapshot,
        headcount_crew: &[[u8; 16]],
        headcount_siblings: &[[u8; 16]],
        headcount_sharing: bool,
    ) -> Option<(HeadcountSnapshot, HeadcountReading)>;
    fn headcount_detail_read(
        &self,
        headcount_snapshot: &HeadcountSnapshot,
        headcount_target: HeadcountTarget,
        headcount_moment: HeadcountMoment,
    ) -> Option<HeadcountDetail>;
}
