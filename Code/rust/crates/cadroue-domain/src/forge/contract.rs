pub mod job_process;
use alloc::{string::String, vec::Vec};

use crate::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessChain, JobProcessRecipe,
};
use crate::nomenclator::contract::{NomenclatorPathPort, NomenclatorTargetRefusal};
use crate::waybill::contract::{
    AcousticianIntent, ColoristIntent, FramerIntent, WaybillDossier, WaybillItem, WaybillStage,
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ForgeTarget {
    pub forge_target_base: String,
    pub forge_target_extension: String,
    pub forge_target_scratch: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ForgeDisposition {
    ForgeExclusion,
    ForgeCopying,
    ForgeEncoding,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ForgeStatus {
    pub forge_status_strategy: ForgeStrategy,
    pub forge_status_entirety: bool,
    pub forge_status_video: ForgeDisposition,
    pub forge_status_audio: ForgeDisposition,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForgeStage {
    pub forge_stage_kind: WaybillStage,
    pub forge_stage_recipe: JobProcessRecipe,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForgeMeasurement {
    pub forge_measurement_source: usize,
    pub forge_measurement_target: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForgePlan {
    pub forge_plan_scratch: String,
    pub forge_plan_stages: Vec<ForgeStage>,
    pub forge_plan_measurements: Vec<ForgeMeasurement>,
    pub forge_plan_join: Option<ForgeBridgeJoin>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForgeBridgeJoin {
    pub forge_join_path: String,
    pub forge_join_parts: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ForgeStrategy {
    ForgeStrategyJoin,
    ForgeStrategyGraph,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ForgeAudioTrack {
    pub forge_track_sample: Option<u32>,
    pub forge_track_channel: Option<u32>,
    pub forge_track_layout: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForgeSource {
    pub forge_source_path: String,
    pub forge_source_video: bool,
    pub forge_source_width: Option<u32>,
    pub forge_source_height: Option<u32>,
    pub forge_source_rate: Option<f64>,
    pub forge_source_pixel: String,
    pub forge_source_audio: bool,
    pub forge_source_sample: Option<u32>,
    pub forge_source_channel: Option<u32>,
    pub forge_source_layout: Option<String>,
    pub forge_source_track: Vec<ForgeAudioTrack>,
    pub forge_source_duration: f64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForgeExitReading {
    pub forge_exit_code: i32,
    pub forge_exit_key: String,
    pub forge_exit_symbol: Option<String>,
    pub forge_exit_visibility: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ForgeRefusal {
    ForgeRefusalTarget(NomenclatorTargetRefusal),
    ForgeRefusalOrigin,
    ForgeRefusalKind,
    ForgeRefusalDuplicate,
    ForgeRefusalOrder,
    ForgeRefusalSource,
    ForgeRefusalScratch,
    ForgeMergeRefusal,
}

pub trait ForgeContract {
    fn forge_status_read(forge_item: &WaybillItem) -> ForgeStatus;

    fn forge_plan_build(
        forge_item: &WaybillItem,
        forge_target: &ForgeTarget,
        forge_write_path: &str,
        forge_sources: &[ForgeSource],
        forge_path_port: &dyn NomenclatorPathPort,
    ) -> Result<ForgePlan, ForgeRefusal>;

    fn forge_repair_build(
        forge_dossier: &WaybillDossier,
        forge_input: &str,
        forge_output: &str,
        forge_coding: Option<&str>,
    ) -> Option<JobProcessRecipe>;

    fn forge_verification_build(forge_input: &str) -> JobProcessRecipe;

    fn forge_salvage_build(
        forge_input: &str,
        forge_origin: f64,
        forge_length: f64,
        forge_output: &str,
    ) -> JobProcessRecipe;

    fn forge_preview_build(
        forge_crop: &FramerIntent,
        forge_color: &ColoristIntent,
        forge_audio: &AcousticianIntent,
    ) -> (Vec<JobProcessAdjustment>, Option<JobProcessChain>);

    fn forge_exit_read(forge_exit_code: i32) -> ForgeExitReading;
}
