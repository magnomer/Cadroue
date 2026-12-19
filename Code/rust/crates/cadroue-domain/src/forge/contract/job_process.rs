use alloc::{string::String, vec::Vec};

use crate::waybill::contract::{
    AcousticianOutput, ColoristBalanceMethod, ColoristPoint, FramerEdges, WaybillTrack,
};

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessValue {
    JobValueWord(String),
    JobValueNumber(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessSetting {
    pub job_setting_option: String,
    pub job_setting_value: JobProcessValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessChannel {
    JobChannelCount(i32),
    JobChannelMono,
    JobChannelStereo,
    JobChannelLayout(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessSound {
    pub job_sound_entirety: bool,
    pub job_sound_encoder: String,
    pub job_sound_quality: Option<JobProcessSetting>,
    pub job_sound_speed: Option<JobProcessSetting>,
    pub job_sound_extras: Vec<JobProcessSetting>,
    pub job_sound_sample: Option<i32>,
    pub job_sound_channel: Option<JobProcessChannel>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessAudio {
    JobAudioExclusion,
    JobAudioCopying { job_audio_entirety: bool },
    JobAudioEncoding(JobProcessSound),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JobProcessTone {
    JobToneBrightness(f64),
    JobToneContrast(f64),
    JobToneSaturation(f64),
    JobToneGamma(f64),
    JobToneRed(f64),
    JobToneGreen(f64),
    JobToneBlue(f64),
    JobToneWeight(f64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobProcessTurn {
    JobClockwiseTurn,
    JobCounterclockwiseTurn,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessAdjustment {
    JobMirrorAdjustment,
    JobInversionAdjustment,
    JobTurnAdjustment(JobProcessTurn),
    JobCropAdjustment(FramerEdges),
    JobToneAdjustment(Vec<JobProcessTone>),
    JobBalanceAdjustment {
        job_balance_method: ColoristBalanceMethod,
        job_balance_saturation: f64,
    },
    JobMixerAdjustment {
        job_mixer_red: f64,
        job_mixer_green: f64,
        job_mixer_blue: f64,
    },
    JobExposureAdjustment(f64),
    JobCurveAdjustment {
        job_curve_master: Option<Vec<ColoristPoint>>,
        job_curve_red: Option<Vec<ColoristPoint>>,
        job_curve_green: Option<Vec<ColoristPoint>>,
        job_curve_blue: Option<Vec<ColoristPoint>>,
    },
    JobScaleAdjustment {
        job_scale_width: i64,
        job_scale_height: i64,
        job_scale_reaction: bool,
        job_scale_range: Option<bool>,
    },
    JobRatioAdjustment,
    JobRangeAdjustment(bool),
    JobFormatAdjustment(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessPicture {
    pub job_picture_encoder: String,
    pub job_picture_option: Option<String>,
    pub job_picture_value: JobProcessValue,
    pub job_picture_argument: String,
    pub job_picture_pass: i32,
    pub job_picture_journal: String,
    pub job_picture_speed: Option<JobProcessSetting>,
    pub job_picture_extras: Vec<JobProcessSetting>,
    pub job_picture_adjustments: Vec<JobProcessAdjustment>,
    pub job_picture_rate: Option<String>,
    pub job_picture_pixel: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessVideo {
    JobVideoExclusion,
    JobVideoCopying,
    JobVideoEncoding(JobProcessPicture),
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessSuffix {
    JobSuffixAbsence,
    JobSuffixSummary,
    JobSuffixMeasurement(Option<JobProcessLoudness>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessChain {
    pub job_chain_entries: Vec<AcousticianOutput>,
    pub job_chain_position: Option<usize>,
    pub job_chain_suffix: JobProcessSuffix,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobProcessOpening {
    JobOpeningRetention,
    JobOpeningBoundary,
    JobOpeningOrigin,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessEntirety {
    pub job_entirety_opening: JobProcessOpening,
    pub job_entirety_source: String,
    pub job_entirety_origin: i64,
    pub job_entirety_span: i64,
    pub job_entirety_treatment: Option<String>,
    pub job_entirety_video: JobProcessVideo,
    pub job_entirety_audio: JobProcessAudio,
    pub job_entirety_tracks: Option<Vec<WaybillTrack>>,
    pub job_entirety_muxer: String,
    pub job_entirety_output: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessTrack {
    pub job_track_sample: u32,
    pub job_track_layout: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessClip {
    pub job_clip_path: String,
    pub job_clip_video: bool,
    pub job_clip_track: usize,
    pub job_clip_duration: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessGraph {
    pub job_graph_sources: Vec<JobProcessClip>,
    pub job_graph_width: u32,
    pub job_graph_height: u32,
    pub job_graph_rate: Option<String>,
    pub job_graph_pixel: String,
    pub job_graph_video: bool,
    pub job_graph_track: Vec<JobProcessTrack>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessCombination {
    pub job_combination_list: String,
    pub job_combination_graph: Option<JobProcessGraph>,
    pub job_combination_video: JobProcessVideo,
    pub job_combination_audio: JobProcessAudio,
    pub job_combination_muxer: String,
    pub job_combination_output: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessRepair {
    pub job_repair_input: String,
    pub job_repair_output: String,
    pub job_repair_flag: Option<String>,
    pub job_repair_detection: Option<String>,
    pub job_repair_encoder: Option<String>,
    pub job_repair_argument: Option<String>,
    pub job_repair_muxer: Option<String>,
    pub job_repair_header: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JobProcessSalvage {
    pub job_salvage_input: String,
    pub job_salvage_origin: f64,
    pub job_salvage_length: f64,
    pub job_salvage_output: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobProcessRecipe {
    JobEntiretyRecipe(JobProcessEntirety),
    JobCombinationRecipe(JobProcessCombination),
    JobExtractRecipe {
        job_recipe_source: String,
        job_recipe_origin: i64,
        job_recipe_span: i64,
        job_recipe_output: String,
    },
    JobAnalysisRecipe {
        job_recipe_input: String,
        job_recipe_chain: JobProcessChain,
    },
    JobTreatmentRecipe {
        job_recipe_input: String,
        job_recipe_chain: JobProcessChain,
        job_recipe_rate: i32,
        job_recipe_output: String,
    },
    JobRepairRecipe(JobProcessRepair),
    JobSalvageRecipe(JobProcessSalvage),
    JobVerificationRecipe {
        job_recipe_input: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobProcessLoudness {
    pub job_loudness_level: String,
    pub job_loudness_peak: String,
    pub job_loudness_range: String,
    pub job_loudness_threshold: String,
    pub job_loudness_offset: String,
}

#[derive(Debug, Eq, PartialEq)]
pub enum JobProcessStatus {
    JobProcessRefusal,
    JobProcessExit,
    JobProcessUncertainty,
}

#[derive(Debug, Eq, PartialEq)]
pub enum JobProcessAnswer {
    JobAnswerInterruption {
        job_process_status: JobProcessStatus,
        job_process_cancellation: bool,
        job_process_reason: String,
    },
    JobAnswerCompletion(Option<JobProcessLoudness>),
    JobAnswerUnavailability {
        job_process_code: i32,
        job_process_reason: String,
    },
    JobAnswerCancellation,
}

pub trait JobProcessPort: Send + Sync {
    fn job_process_run(
        &self,
        job_program: &str,
        job_level: &str,
        job_recipe: &JobProcessRecipe,
        job_cancellation: &dyn Fn() -> bool,
        job_output: &mut dyn FnMut(&str),
    ) -> JobProcessAnswer;

    fn job_list_format(&self, job_parts: &[String]) -> String;

    fn job_picture_format(&self, job_adjustments: &[JobProcessAdjustment]) -> String;

    fn job_chain_format(&self, job_chain: &JobProcessChain) -> String;
}
