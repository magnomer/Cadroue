use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CacheFailure {
    CachePathFailure(String),
    CacheInvalidFailure,
    CacheCorruptFailure,
    CacheStorageFailure(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheKind {
    CacheKindFinding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheStamp {
    pub cache_stamp_path: String,
    pub cache_stamp_size: u64,
    pub cache_stamp_time: i64,
    pub cache_stamp_duration: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheDefectKind {
    CacheDefectContainer,
    CacheDefectTruncation,
    CacheDefectTransport,
    CacheDefectMetadata,
    CacheDefectIndex,
    CacheDefectFraming,
    CacheDefectConfiguration,
    CacheDefectTiming,
    CacheSecondaryDefect,
    CacheSliceDefect,
    CacheCodedDefect,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CacheSalvageForm {
    #[default]
    CacheSalvageReunion,
    CacheSalvageSeparation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CacheSalvageBasis {
    #[default]
    CacheSalvageSource,
    CacheRepairedBasis,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CachePlanEntry {
    pub cache_plan_kind: CacheDefectKind,
    pub cache_plan_repair: bool,
    pub cache_plan_persistence: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CachePlanSalvage {
    pub cache_plan_activity: bool,
    pub cache_plan_persistence: bool,
    pub cache_plan_form: CacheSalvageForm,
    pub cache_plan_basis: CacheSalvageBasis,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CachePlan {
    pub cache_plan_entry: Vec<CachePlanEntry>,
    pub cache_plan_salvage: CachePlanSalvage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheBundle {
    pub cache_bundle_anchor: Vec<u64>,
    pub cache_bundle_span: Vec<u32>,
    pub cache_bundle_grid: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CachePeak {
    pub cache_peak_value: Vec<u8>,
    pub cache_peak_millisecond: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheChainKind {
    CacheChainDivision,
    CacheChainEdit,
    CacheChainFix,
    CacheChainAudio,
    CacheChainConversion,
    CacheChainCombination,
    CacheChainChannel,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CacheChainNaming {
    #[default]
    CacheChainBase,
    CacheChainStem,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheChainJoin {
    CacheChainAbsence,
    CacheChainConjunction,
    CacheChainDisjunction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheChainClause {
    pub cache_clause_value: String,
    pub cache_clause_case: bool,
    pub cache_clause_join: CacheChainJoin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CacheChainContent {
    CacheChainFilename {
        cache_filename_inclusion: CacheChainClause,
        cache_filename_prefix: CacheChainClause,
        cache_filename_end: CacheChainClause,
        cache_filename_extension: CacheChainClause,
    },
    CacheChainPattern {
        cache_pattern_regex: String,
        cache_whole_filename: bool,
    },
    CacheChainRemainder,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheChainRule {
    pub cache_rule_target: [u8; 16],
    pub cache_rule_content: CacheChainContent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheChainInput {
    pub cache_input_path: String,
    pub cache_input_stage: [u8; 16],
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CacheChainStream {
    pub cache_stream_selection: String,
    pub cache_stream_mode: String,
    pub cache_stream_encoder: String,
    pub cache_stream_rate: String,
    pub cache_stream_quality: String,
    pub cache_stream_speed: String,
    pub cache_stream_option: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CacheChainVideo {
    pub cache_video_stream: CacheChainStream,
    pub cache_video_size: String,
    pub cache_video_reactivity: bool,
    pub cache_video_framerate: String,
    pub cache_video_pixel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CacheChainAudio {
    pub cache_audio_stream: CacheChainStream,
    pub cache_audio_sample: String,
    pub cache_audio_channel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CacheChainEncoding {
    pub cache_encoding_pattern: String,
    pub cache_encoding_container: String,
    pub cache_encoding_extension: String,
    pub cache_encoding_location: String,
    pub cache_encoding_folder: String,
    pub cache_encoding_video: CacheChainVideo,
    pub cache_encoding_audio: CacheChainAudio,
    pub cache_encoding_profile: String,
    pub cache_encoding_collision: String,
    pub cache_encoding_suffix: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CacheChainFolder {
    pub cache_folder_subfolder: String,
    pub cache_folder_sibling: String,
    pub cache_folder_custom: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CacheChainSelection {
    pub cache_selection_identifier: u64,
    pub cache_selection_name: String,
    pub cache_selection_encoding: CacheChainEncoding,
    pub cache_selection_folder: CacheChainFolder,
    pub cache_output_suffix: String,
    pub cache_source_suffix: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheChainStage {
    pub cache_stage_key: [u8; 16],
    pub cache_stage_tab: [u8; 16],
    pub cache_stage_kind: CacheChainKind,
    pub cache_stage_title: String,
    pub cache_stage_automation: bool,
    pub cache_stage_selection: Option<CacheChainSelection>,
    pub cache_stage_grouping: bool,
    pub cache_stage_strictness: bool,
    pub cache_stage_naming: CacheChainNaming,
    pub cache_stage_target: [u8; 16],
    pub cache_stage_branch: Vec<[u8; 16]>,
    pub cache_stage_rule: Vec<CacheChainRule>,
    pub cache_stage_input: Vec<CacheChainInput>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheChain {
    pub cache_chain_batch: [u8; 16],
    pub cache_chain_entry: [u8; 16],
    pub cache_chain_time: i64,
    pub cache_chain_stage: Vec<CacheChainStage>,
    pub cache_chain_receipt: Vec<[u8; 16]>,
}

pub trait CacheStorePort: Send + Sync {
    fn cache_stamp_read(&self, cache_path: &str, cache_duration: u64)
    -> Result<CacheStamp, String>;

    fn cache_entry_read(
        &self,
        cache_kind: CacheKind,
        cache_stamp: &CacheStamp,
    ) -> Result<Option<Vec<u8>>, String>;

    fn cache_entry_save(
        &self,
        cache_kind: CacheKind,
        cache_stamp: &CacheStamp,
        cache_payload: &[u8],
    ) -> Result<bool, String>;

    fn cache_plan_read(&self, cache_stamp: &CacheStamp) -> Result<Option<CachePlan>, CacheFailure>;

    fn cache_plan_save(
        &self,
        cache_stamp: &CacheStamp,
        cache_plan: &CachePlan,
    ) -> Result<(), CacheFailure>;

    fn cache_bundle_read(
        &self,
        cache_stamp: &CacheStamp,
    ) -> Result<Option<CacheBundle>, CacheFailure>;

    fn cache_bundle_save(
        &self,
        cache_stamp: &CacheStamp,
        cache_bundle: &CacheBundle,
    ) -> Result<(), CacheFailure>;

    fn cache_peak_read(&self, cache_stamp: &CacheStamp) -> Result<Option<CachePeak>, CacheFailure>;

    fn cache_peak_save(
        &self,
        cache_stamp: &CacheStamp,
        cache_peak: &CachePeak,
    ) -> Result<(), CacheFailure>;

    fn cache_chain_read(&self, cache_batch: [u8; 16]) -> Result<Option<CacheChain>, CacheFailure>;

    fn cache_chain_save(&self, cache_chain: &CacheChain) -> Result<(), CacheFailure>;

    fn cache_chain_delete(&self, cache_batch: [u8; 16]) -> Result<(), CacheFailure>;
}

pub trait CacheContract {
    fn cache_path_check(cache_path: &str) -> Result<(), CacheFailure>;

    fn cache_stamp_check(cache_stamp: &CacheStamp) -> bool;
}
