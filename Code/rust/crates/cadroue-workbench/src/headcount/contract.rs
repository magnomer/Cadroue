use alloc::collections::BTreeMap;
use alloc::{boxed::Box, string::String, vec::Vec};

use cadroue_application::depot::DepotEntrance;
use cadroue_application::headcount::HeadcountEntrance as HeadcountApplication;
use cadroue_application::timekeeper::TimekeeperEntrance;
use cadroue_application::wayfinder::WayfinderEntrance;

use crate::foreman::contract::ForemanSession;

pub use crate::headcount::HeadcountSession;

pub type HeadcountRack = BTreeMap<[u8; 16], HeadcountSession>;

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

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountAdvance {
    pub headcount_identity: [u8; 16],
    pub headcount_fraction: f64,
    pub headcount_message: String,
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
    pub headcount_length: u128,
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
    pub headcount_opening: Option<i64>,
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeadcountView {
    pub headcount_sheets: Vec<HeadcountSheet>,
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
    pub headcount_creation: i64,
    pub headcount_onset: Option<i64>,
    pub headcount_terminus: Option<i64>,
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

#[derive(Clone, Debug, PartialEq)]
pub enum HeadcountDetail {
    HeadcountDetailLine(Box<HeadcountJob>),
    HeadcountDetailBatch(HeadcountBatch),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadcountOffer {
    HeadcountOfferAbsence,
    HeadcountOfferRenewal(usize),
    HeadcountOfferCancellation(usize),
    HeadcountOfferRelay(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadcountRefusal {
    HeadcountAbsence = 2,
    HeadcountUnavailability = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadcountState {
    HeadcountStateAbsence = 0,
    HeadcountStateValue = 1,
    HeadcountStateMeasurement = 2,
    HeadcountStateMedia = 3,
    HeadcountStateSetting = 4,
    HeadcountStateSound = 5,
}
pub struct HeadcountObservation {
    pub(super) headcount_sharing: bool,
    pub(super) headcount_crew: Vec<[u8; 16]>,
    pub(super) headcount_siblings: Vec<[u8; 16]>,
    pub(super) headcount_advance: Vec<HeadcountAdvance>,
}

pub trait HeadcountContract {
    fn headcount_create(
        &self,
        headcount_application: HeadcountApplication,
        headcount_depot: DepotEntrance,
        wayfinder_entrance: WayfinderEntrance,
        headcount_timekeeper: TimekeeperEntrance,
    ) -> HeadcountSession;

    fn headcount_observation_read(
        &self,
        headcount_foreman: &ForemanSession,
        headcount_tab: [u8; 16],
    ) -> HeadcountObservation;

    fn headcount_load(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_observation: HeadcountObservation,
    ) -> Result<(), HeadcountRefusal>;
    fn headcount_view_read(
        &self,
        headcount_rack: &HeadcountRack,
        headcount_foreman: &ForemanSession,
        headcount_tab: [u8; 16],
    ) -> Result<(bool, HeadcountView), HeadcountRefusal>;
    fn headcount_select(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_identity: [u8; 16],
        headcount_range: bool,
        headcount_inversion: bool,
        headcount_order: &[[u8; 16]],
    ) -> bool;

    fn headcount_batch_select(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_batch: [u8; 16],
    ) -> bool;

    fn headcount_detail_read(
        &self,
        headcount_rack: &HeadcountRack,
        headcount_tab: [u8; 16],
    ) -> Result<HeadcountDetail, HeadcountRefusal>;
    fn headcount_selection_read(&self, headcount_session: &HeadcountSession) -> Vec<[u8; 16]>;

    fn headcount_selection_remove(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_list: &[[u8; 16]],
    );

    fn headcount_selection_clear(&self, headcount_session: &mut HeadcountSession);

    fn headcount_batch_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_batch: [u8; 16],
    ) -> Vec<[u8; 16]>;

    fn headcount_offer_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> HeadcountOffer;

    fn headcount_relay_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> Vec<String>;

    fn headcount_restart_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> Vec<[u8; 16]>;

    fn headcount_cancel_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> (Vec<[u8; 16]>, Vec<[u8; 16]>);
}
