use alloc::{string::String, vec::Vec};

use crate::vault::contract::{
    VaultAudioRetention, VaultBalance, VaultCropPlan, VaultCurve, VaultDetectorSetting,
    VaultExposure, VaultGamma, VaultTone,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DioramaStatus {
    DioramaLoadedStatus,
    DioramaMissingStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DioramaStoreRefusal {
    DioramaNameRefusal,
    DioramaInvalidRefusal,
    DioramaCorruptRefusal,
    DioramaReadRefusal(String),
    DioramaWriteRefusal(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DioramaTabKind {
    DioramaTabDivision,
    DioramaTabEdit,
    DioramaTabFix,
    DioramaTabAudio,
    DioramaTabConversion,
    DioramaTabMerger,
    DioramaTabChannel,
    DioramaTabBatch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DioramaRuleJoin {
    DioramaRuleAbsence,
    DioramaRuleConjunction,
    DioramaRuleDisjunction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaRuleClause {
    pub diorama_clause_value: String,
    pub diorama_clause_case: bool,
    pub diorama_clause_join: DioramaRuleJoin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DioramaRuleContent {
    DioramaRuleFilename {
        diorama_filename_inclusion: DioramaRuleClause,
        diorama_filename_prefix: DioramaRuleClause,
        diorama_filename_end: DioramaRuleClause,
        diorama_filename_extension: DioramaRuleClause,
    },
    DioramaRulePattern {
        diorama_pattern_regex: String,
        diorama_whole_filename: bool,
    },
    DioramaRuleRemainder,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaRule {
    pub diorama_rule_target: Option<usize>,
    pub diorama_rule_content: DioramaRuleContent,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DioramaCropRetention {
    pub diorama_crop_retention: bool,
    pub diorama_skip_retention: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DioramaEditRetention {
    pub diorama_edit_plan: VaultCropPlan,
    pub diorama_edit_retention: DioramaCropRetention,
    pub diorama_edit_balance: Option<VaultBalance>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaColorRetention {
    pub diorama_exposure_retention: Option<VaultExposure>,
    pub diorama_brightness_retention: Option<VaultTone>,
    pub diorama_contrast_retention: Option<VaultTone>,
    pub diorama_gamma_retention: Option<VaultGamma>,
    pub diorama_saturation_retention: Option<VaultTone>,
    pub diorama_curve_retention: Option<VaultCurve>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaFixStage {
    pub diorama_fix_kind: String,
    pub diorama_fix_repair: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaFixSalvage {
    pub diorama_fix_flag: bool,
    pub diorama_fix_form: String,
    pub diorama_fix_basis: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DioramaFixRetention {
    pub diorama_fix_stage: Vec<DioramaFixStage>,
    pub diorama_fix_salvage: Option<DioramaFixSalvage>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaDetectorRetention {
    pub diorama_detector_item: Vec<VaultDetectorSetting>,
    pub diorama_detector_flag: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DioramaGroupRetention {
    pub diorama_group_mode: u8,
    pub diorama_group_criterion: u8,
    pub diorama_group_naming: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaInspector {
    pub diorama_inspector_edit: Option<DioramaEditRetention>,
    pub diorama_inspector_color: Option<DioramaColorRetention>,
    pub diorama_inspector_fix: Option<DioramaFixRetention>,
    pub diorama_inspector_audio: Option<VaultAudioRetention>,
    pub diorama_inspector_detector: Option<DioramaDetectorRetention>,
    pub diorama_inspector_group: Option<DioramaGroupRetention>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaDetail {
    pub diorama_detail_inspector: Option<DioramaInspector>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaTabEntry {
    pub diorama_panel_width: Vec<f64>,
    pub diorama_export_hiding: bool,
    pub diorama_panel_fold: Vec<usize>,
    pub diorama_auto_relay: bool,
    pub diorama_rule_list: Vec<DioramaRule>,
    pub diorama_detail: DioramaDetail,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaSection {
    pub diorama_section_origin: u64,
    pub diorama_section_end: u64,
    pub diorama_section_color: u32,
    pub diorama_section_name: String,
    pub diorama_section_prefix: String,
    pub diorama_section_suffix: String,
    pub diorama_section_concealment: bool,
    pub diorama_section_detection: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaMedia {
    pub diorama_media_path: Vec<String>,
    pub diorama_media_source: Option<String>,
    pub diorama_media_section: Vec<DioramaSection>,
    pub diorama_media_selection: Vec<usize>,
    pub diorama_media_file: Vec<usize>,
    pub diorama_media_origin: Option<u64>,
    pub diorama_media_limit: Option<u64>,
    pub diorama_media_position: i64,
    pub diorama_media_volume: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaTab {
    pub diorama_tab_kind: DioramaTabKind,
    pub diorama_tab_name: String,
    pub diorama_tab_output: Option<String>,
    pub diorama_tab_entry: DioramaTabEntry,
    pub diorama_tab_relay: i32,
    pub diorama_tab_media: Option<DioramaMedia>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaDocument {
    pub diorama_revision: u32,
    pub diorama_name: String,
    pub diorama_default_tab: bool,
    pub diorama_tab_list: Vec<DioramaTab>,
    pub diorama_tab_index: usize,
}

pub trait DioramaStorePort: Send + Sync {
    fn diorama_catalogue_load(
        &self,
    ) -> Result<(DioramaStatus, Vec<DioramaDocument>), DioramaStoreRefusal>;

    fn diorama_startup_load(&self) -> Result<Option<DioramaDocument>, DioramaStoreRefusal>;

    fn diorama_startup_save(
        &self,
        diorama_document: &DioramaDocument,
    ) -> Result<(), DioramaStoreRefusal>;

    fn diorama_scene_save(
        &self,
        diorama_document: &DioramaDocument,
        diorama_import_flag: bool,
    ) -> Result<String, DioramaStoreRefusal>;

    fn diorama_scene_delete(&self, diorama_name: &str) -> Result<bool, DioramaStoreRefusal>;

    fn diorama_file_export(
        &self,
        diorama_path: &str,
        diorama_document: &DioramaDocument,
    ) -> Result<(), DioramaStoreRefusal>;

    fn diorama_file_import(
        &self,
        diorama_path: &str,
        diorama_stem: &str,
        diorama_fallback: &str,
    ) -> Result<DioramaDocument, DioramaStoreRefusal>;
}

pub trait DioramaContract {
    fn diorama_name_check(diorama_name: &str) -> Result<(), DioramaStoreRefusal>;

    fn diorama_scene_check(diorama_document: &DioramaDocument) -> Result<(), DioramaStoreRefusal>;
}
