use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VaultFailure {
    VaultPathFailure(String),
    VaultInvalidFailure,
    VaultCorruptFailure,
    VaultStorageFailure(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaultStageKind {
    VaultStageHighpass,
    VaultStageLowpass,
    VaultStageNoise,
    VaultStageEqualizer,
    VaultStageVolume,
    VaultStageLeveling,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VaultAudioValue {
    VaultHighpassValue([f64; 4]),
    VaultLowpassValue([f64; 4]),
    VaultNoiseValue([f64; 7]),
    VaultEqualizerValue(Vec<f64>),
    VaultVolumeValue(f64),
    VaultLevelingValue(f64, [f64; 8]),
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultAudioStage {
    pub vault_stage_activity: bool,
    pub vault_stage_value: VaultAudioValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultAudioPlan {
    pub vault_audio_skip: bool,
    pub vault_audio_stage: Vec<VaultAudioStage>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultAudioRetention {
    pub vault_retention_stage: Vec<VaultAudioStage>,
    pub vault_retention_skip: Option<bool>,
    pub vault_retention_order: Vec<VaultStageKind>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultAudioEntry {
    pub vault_audio_plan: VaultAudioPlan,
    pub vault_audio_retention: Option<VaultAudioRetention>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaultRotation {
    VaultRotationAbsence,
    VaultClockwiseRotation,
    VaultRotationHalf,
    VaultCounterclockwiseRotation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VaultCropPlan {
    pub vault_left_edge: u32,
    pub vault_top_edge: u32,
    pub vault_right_edge: u32,
    pub vault_bottom_edge: u32,
    pub vault_crop_rotation: VaultRotation,
    pub vault_horizontal_flip: bool,
    pub vault_vertical_flip: bool,
    pub vault_crop_activation: bool,
    pub vault_ratio_fixation: bool,
    pub vault_ratio_tolerance: bool,
    pub vault_ratio_width: u32,
    pub vault_ratio_height: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaultBalanceMethod {
    VaultBalanceAverage,
    VaultBalanceExtremum,
    VaultBalanceMedian,
    VaultBalanceManual,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaultBalance {
    pub vault_balance_activity: bool,
    pub vault_balance_method: VaultBalanceMethod,
    pub vault_balance_saturation: f64,
    pub vault_balance_gain: [f64; 3],
    pub vault_balance_sample: Option<[u8; 3]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaultColorStage {
    VaultColorBalance,
    VaultColorExposure,
    VaultColorBrightness,
    VaultColorContrast,
    VaultColorGamma,
    VaultColorSaturation,
    VaultColorCurve,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaultExposure {
    pub vault_exposure_activity: bool,
    pub vault_exposure_value: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaultTone {
    pub vault_tone_activity: bool,
    pub vault_tone_value: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaultGamma {
    pub vault_gamma_activity: bool,
    pub vault_gamma_master: f64,
    pub vault_gamma_red: f64,
    pub vault_gamma_green: f64,
    pub vault_gamma_blue: f64,
    pub vault_gamma_highlight: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaultChannel {
    VaultChannelMaster,
    VaultChannelRed,
    VaultChannelGreen,
    VaultChannelBlue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaultCurvePoint {
    pub vault_point_id: [u8; 16],
    pub vault_point_input: f64,
    pub vault_point_output: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultCurve {
    pub vault_curve_activity: bool,
    pub vault_curve_channel: VaultChannel,
    pub vault_curve_master: Vec<VaultCurvePoint>,
    pub vault_curve_red: Vec<VaultCurvePoint>,
    pub vault_curve_green: Vec<VaultCurvePoint>,
    pub vault_curve_blue: Vec<VaultCurvePoint>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultColor {
    pub vault_color_order: Vec<VaultColorStage>,
    pub vault_color_exposure: VaultExposure,
    pub vault_color_brightness: VaultTone,
    pub vault_color_contrast: VaultTone,
    pub vault_color_gamma: VaultGamma,
    pub vault_color_saturation: VaultTone,
    pub vault_color_curve: VaultCurve,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VaultEditEntry {
    pub vault_edit_crop: Option<VaultCropPlan>,
    pub vault_edit_omission: Option<bool>,
    pub vault_edit_balance: Option<VaultBalance>,
    pub vault_edit_color: Option<VaultColor>,
    pub vault_edit_duration: Option<u128>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VaultEditDraft {
    pub vault_draft_crop: Option<VaultCropPlan>,
    pub vault_draft_omission: Option<bool>,
    pub vault_draft_balance: Option<VaultBalance>,
    pub vault_draft_color: Option<VaultColor>,
    pub vault_draft_duration: Option<u128>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VaultDetectorSetting {
    pub vault_setting_kind: i32,
    pub vault_setting_activation: bool,
    pub vault_setting_mode: i32,
    pub vault_setting_profile: String,
    pub vault_setting_minimum: f64,
    pub vault_setting_coverage: f64,
    pub vault_setting_tolerance: f64,
    pub vault_setting_sensitivity: f64,
    pub vault_setting_threshold: f64,
    pub vault_setting_interval: f64,
    pub vault_setting_hue: f64,
    pub vault_setting_saturation: f64,
    pub vault_setting_brightness: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VaultDetectorEntry {
    pub vault_detector_item: Vec<VaultDetectorSetting>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VaultStorageMode {
    VaultFileMode,
    VaultFolderMode(String),
}

pub trait VaultStorePort: Send + Sync {
    fn vault_audio_read(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
    ) -> Result<Option<VaultAudioEntry>, VaultFailure>;

    fn vault_audio_write(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_entry: &VaultAudioEntry,
    ) -> Result<(), VaultFailure>;

    fn vault_edit_read(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
    ) -> Result<Option<VaultEditEntry>, VaultFailure>;

    fn vault_edit_write(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_entry: &VaultEditEntry,
    ) -> Result<(), VaultFailure>;

    fn vault_edit_update(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_draft: &VaultEditDraft,
    ) -> Result<(), VaultFailure>;

    fn vault_detector_read(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
    ) -> Result<Option<VaultDetectorEntry>, VaultFailure>;

    fn vault_detector_write(
        &self,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_entry: &VaultDetectorEntry,
    ) -> Result<(), VaultFailure>;
}

pub trait VaultContract {
    fn vault_path_check(vault_path: &str) -> Result<(), VaultFailure>;

    fn vault_audio_check(vault_entry: &VaultAudioEntry) -> Result<(), VaultFailure>;

    fn vault_edit_check(vault_entry: &VaultEditEntry) -> Result<(), VaultFailure>;

    fn vault_draft_check(vault_draft: &VaultEditDraft) -> Result<(), VaultFailure>;

    fn vault_edit_apply(
        vault_base: Option<VaultEditEntry>,
        vault_draft: &VaultEditDraft,
    ) -> VaultEditEntry;

    fn vault_detector_check(vault_entry: &VaultDetectorEntry) -> Result<(), VaultFailure>;
}
