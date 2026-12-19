mod acoustician;
mod colorist;
mod framer;
mod mender;
mod pathologist;

use alloc::{string::String, vec::Vec};

use crate::nomenclator::contract::{NomenclatorPathPort, NomenclatorTargetRefusal};
use crate::notary::contract::{NotarySample, NotarySummary};

pub const WAYBILL_TICK_SCALE: f64 = 1e-7;

pub use acoustician::*;
pub use colorist::*;
pub use framer::*;
pub use mender::*;
pub use pathologist::*;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WaybillFolderSelection {
    pub waybill_folder_subfolder: String,
    pub waybill_folder_sibling: String,
    pub waybill_folder_custom: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaybillEncoding {
    pub waybill_encoding_pattern: String,
    pub waybill_encoding_container: String,
    pub waybill_encoding_extension: String,
    pub waybill_encoding_location: String,
    pub waybill_encoding_folder: String,
    pub waybill_encoding_video: WaybillEncodingVideo,
    pub waybill_encoding_audio: WaybillEncodingAudio,
    pub waybill_encoding_profile: String,
    pub waybill_encoding_collision: String,
    pub waybill_encoding_suffix: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaybillEncodingStream {
    pub waybill_stream_selection: String,
    pub waybill_stream_mode: String,
    pub waybill_stream_encoder: String,
    pub waybill_stream_rate: String,
    pub waybill_stream_quality: String,
    pub waybill_stream_speed: String,
    pub waybill_stream_extras: Vec<(String, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaybillEncodingVideo {
    pub waybill_video_stream: WaybillEncodingStream,
    pub waybill_video_size: String,
    pub waybill_reactive_sizing: bool,
    pub waybill_video_fps: String,
    pub waybill_video_pixel: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaybillEncodingAudio {
    pub waybill_audio_stream: WaybillEncodingStream,
    pub waybill_audio_sample: String,
    pub waybill_audio_channels: String,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WaybillPreservation {
    WaybillExactPreservation,
    WaybillPreservationPacket,
    WaybillCodedPreservation,
    WaybillDecodedPreservation,
    WaybillPreservationLoss,
    WaybillPreservationApproximation,
    WaybillPreservationUncertainty,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WaybillValidation {
    WaybillValidationAbsence,
    WaybillValidationSuccess,
    WaybillValidationFailure,
    WaybillValidationIndeterminacy,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WaybillCategory {
    WaybillCategoryEquivalence,
    WaybillCategoryContainer,
    WaybillCategoryTruncation,
    WaybillCategoryTransport,
    WaybillCategoryMetadata,
    WaybillCategoryIndex,
    WaybillCategoryPacket,
    WaybillCategoryConfiguration,
    WaybillCategoryTimeline,
    WaybillSecondaryCategory,
    WaybillSelectiveCategory,
    WaybillRecodedCategory,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WaybillDirective {
    #[default]
    WaybillDirectiveAbsence,
    WaybillDirectiveDump,
    WaybillDirectiveExtraction,
    WaybillStandardAnnex,
    WaybillEfficiencyAnnex,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WaybillTiming {
    pub waybill_timing_presentation: bool,
    pub waybill_timing_decoding: bool,
    pub waybill_timing_discard: bool,
    pub waybill_timing_tolerance: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaybillDossier {
    pub dossier_kind: PathologistKind,
    pub dossier_category: WaybillCategory,
    pub dossier_preservation: WaybillPreservation,
    pub dossier_validation: WaybillValidation,
    pub dossier_recovery: PathologistRecovery,
    pub dossier_confidence: f64,
    pub dossier_evidence: String,
    pub dossier_offset: Option<u64>,
    pub dossier_directive: WaybillDirective,
    pub dossier_timing: WaybillTiming,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WaybillKind {
    WaybillKindDivision,
    WaybillKindEdit,
    WaybillKindFix,
    WaybillKindAudio,
    WaybillKindConversion,
    WaybillKindCombination,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WaybillMoment {
    pub waybill_moment_ticks: i64,
    pub waybill_moment_offset: i16,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WaybillState {
    #[default]
    WaybillPendingState,
    WaybillStateRunning,
    WaybillStateCompletion,
    WaybillStateFailure,
    WaybillUnresolvedState,
    WaybillPartialState,
    WaybillStateBlockage,
    WaybillStateCancellation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WaybillStage {
    #[default]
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
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaybillRunTime {
    pub waybill_start_time: Option<WaybillMoment>,
    pub waybill_finish_time: Option<WaybillMoment>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaybillRunState {
    pub waybill_run_time: WaybillRunTime,
    pub waybill_run_bytes: Option<i64>,
    pub waybill_run_media: Option<NotarySummary>,
    pub waybill_run_stage: WaybillStage,
    pub waybill_state: WaybillState,
    pub waybill_run_message: String,
    pub waybill_run_fraction: f64,
    pub waybill_run_code: Option<i32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WaybillStream {
    WaybillStreamVideo,
    WaybillStreamAudio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WaybillTrack {
    pub waybill_track_index: u32,
    pub waybill_track_stream: WaybillStream,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaybillItem {
    pub waybill_identity: [u8; 16],
    pub waybill_batch: [u8; 16],
    pub waybill_kind: WaybillKind,
    pub waybill_source: String,
    pub waybill_origin: i64,
    pub waybill_end: i64,
    pub waybill_output_name: String,
    pub waybill_output_path: String,
    pub waybill_output: WaybillEncoding,
    pub waybill_crop: FramerIntent,
    pub waybill_video: ColoristIntent,
    pub waybill_audio: AcousticianIntent,
    pub waybill_merge_sources: Vec<String>,
    pub waybill_dossiers: Vec<WaybillDossier>,
    pub waybill_fix: MenderIntent,
    pub waybill_time: WaybillMoment,
    pub waybill_source_bytes: Option<i64>,
    pub waybill_merge_bytes: Vec<i64>,
    pub waybill_source_media: Option<NotarySummary>,
    pub waybill_run_state: WaybillRunState,
    pub waybill_tracks: Option<Vec<WaybillTrack>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaybillVideoProjection {
    pub waybill_video_edges: FramerEdges,
    pub waybill_crop_activity: bool,
    pub waybill_color_activity: bool,
    pub waybill_video_effects: ColoristEffects,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaybillChain {
    pub waybill_chain_entries: Vec<AcousticianEntry>,
    pub waybill_chain_pass: Option<usize>,
}

pub trait WaybillContract {
    fn waybill_folder_select(
        waybill_location: &str,
        waybill_folders: &WaybillFolderSelection,
    ) -> String;

    fn waybill_folder_resolve(
        waybill_location: &str,
        waybill_folders: &WaybillFolderSelection,
        waybill_source_folder: &str,
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<String, NomenclatorTargetRefusal>;

    fn waybill_intent_resolve(colorist_intent: &ColoristIntent) -> ColoristEffects;

    fn waybill_video_resolve(waybill_item: &WaybillItem) -> WaybillVideoProjection;

    fn waybill_chain_resolve(
        acoustician_intent: &AcousticianIntent,
        waybill_sample: Option<u32>,
    ) -> WaybillChain;

    fn waybill_instant_read(waybill_moment: WaybillMoment) -> i128;

    fn waybill_duration_read(waybill_item: &WaybillItem, waybill_merge_seconds: f64) -> f64;

    fn waybill_finding_resolve(diagnosis_facts: DiagnosisFacts) -> Vec<PathologistFinding>;

    fn waybill_finding_select(
        pathologist_findings: Vec<PathologistFinding>,
        pathologist_kinds: &[PathologistKind],
    ) -> Vec<PathologistFinding>;

    fn waybill_fix_select(
        waybill_intent: &MenderIntent,
        waybill_dossiers: &[WaybillDossier],
    ) -> MenderSelection;

    fn waybill_stagnation_check(
        waybill_prior_list: &[WaybillDossier],
        waybill_current: &[WaybillDossier],
    ) -> bool;

    fn waybill_fix_validate(
        waybill_source_video: bool,
        waybill_output_video: Option<bool>,
        waybill_verification_flag: bool,
        waybill_slice_flag: bool,
    ) -> WaybillState;

    fn waybill_salvage_check(waybill_intent: &MenderIntent) -> bool;

    fn waybill_span_resolve(waybill_packets: &[NotarySample]) -> Vec<MenderSpan>;

    fn waybill_salvage_select(
        waybill_spans: &[MenderSpan],
        waybill_mode: MenderSalvageMode,
    ) -> Vec<MenderSpan>;
}
