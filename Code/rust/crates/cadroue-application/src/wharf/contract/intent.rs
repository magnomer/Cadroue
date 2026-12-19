use alloc::{string::String, vec::Vec};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WharfEdges {
    pub wharf_left_edge: u32,
    pub wharf_top_edge: u32,
    pub wharf_right_edge: u32,
    pub wharf_bottom_edge: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfRotation {
    #[default]
    WharfRotationAbsence,
    WharfClockwiseRotation,
    WharfRotationHalf,
    WharfCounterclockwiseRotation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WharfFlip {
    pub wharf_horizontal_flip: bool,
    pub wharf_vertical_flip: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WharfCrop {
    pub wharf_crop_edges: WharfEdges,
    pub wharf_crop_rotation: WharfRotation,
    pub wharf_crop_flip: WharfFlip,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WharfPoint {
    pub wharf_point_input: f64,
    pub wharf_point_output: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfBalanceMethod {
    WharfMethodAverage,
    WharfMethodExtremum,
    WharfMethodMedian,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WharfColorStage {
    WharfStageBalance {
        wharf_stage_method: WharfBalanceMethod,
        wharf_stage_saturation: f64,
    },
    WharfStageManual {
        wharf_stage_saturation: f64,
        wharf_stage_red: f64,
        wharf_stage_green: f64,
        wharf_stage_blue: f64,
    },
    WharfStageExposure {
        wharf_stage_value: f64,
    },
    WharfStageBrightness {
        wharf_stage_value: f64,
    },
    WharfStageContrast {
        wharf_stage_value: f64,
    },
    WharfStageGamma {
        wharf_stage_gamma: f64,
        wharf_stage_red: f64,
        wharf_stage_green: f64,
        wharf_stage_blue: f64,
        wharf_stage_highlight: f64,
    },
    WharfStageSaturation {
        wharf_stage_value: f64,
    },
    WharfStageCurve {
        wharf_stage_master: Vec<WharfPoint>,
        wharf_stage_red: Vec<WharfPoint>,
        wharf_stage_green: Vec<WharfPoint>,
        wharf_stage_blue: Vec<WharfPoint>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfColorOutput {
    pub wharf_output_activity: bool,
    pub wharf_output_stage: WharfColorStage,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WharfColorIntent {
    pub wharf_color_steps: Vec<WharfColorOutput>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WharfBand {
    pub wharf_band_frequency: f64,
    pub wharf_band_gain: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfGrain {
    WharfGrainWhite,
    WharfGrainVinyl,
    WharfGrainShellac,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WharfLeveling {
    pub wharf_leveling_target: f64,
    pub wharf_leveling_peak: f64,
    pub wharf_leveling_range: f64,
    pub wharf_dual_switch: bool,
    pub wharf_leveling_frame: f64,
    pub wharf_leveling_gauss: f64,
    pub wharf_leveling_gain: f64,
    pub wharf_leveling_compress: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WharfFilterSetting {
    pub wharf_filter_frequency: f64,
    pub wharf_filter_stages: u8,
    pub wharf_filter_poles: u8,
    pub wharf_filter_resonance: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WharfAudioStage {
    WharfStageVolume {
        wharf_audio_gain: f64,
    },
    WharfStageLoudness(WharfLeveling),
    WharfStageDynamics(WharfLeveling),
    WharfStageNoise {
        wharf_audio_reduction: f64,
        wharf_audio_threshold: f64,
        wharf_audio_track: bool,
        wharf_audio_grain: WharfGrain,
        wharf_audio_smoothness: f64,
        wharf_audio_adaptivity: f64,
        wharf_audio_residual: f64,
    },
    WharfStageHighpass(WharfFilterSetting),
    WharfStageLowpass(WharfFilterSetting),
    WharfStageEqualizer {
        wharf_audio_bands: Vec<WharfBand>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfAudioOutput {
    pub wharf_audio_activity: bool,
    pub wharf_audio_stage: WharfAudioStage,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WharfAudioIntent {
    pub wharf_audio_steps: Vec<WharfAudioOutput>,
    pub wharf_audio_skip: bool,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WharfFixKind {
    WharfKindContainer,
    WharfKindTruncation,
    WharfKindTransport,
    WharfKindMetadata,
    WharfKindIndex,
    WharfKindFraming,
    WharfKindConfiguration,
    WharfKindTiming,
    WharfSecondaryFault,
    WharfSliceFault,
    WharfCodedFault,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WharfOperation {
    pub wharf_operation_kind: WharfFixKind,
    pub wharf_operation_repair: bool,
    pub wharf_operation_persistence: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfSalvageMode {
    #[default]
    WharfSalvageReassembly,
    WharfSalvageSeparation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfSalvageBasis {
    #[default]
    WharfSalvageOrigin,
    WharfRepairedBasis,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WharfSalvage {
    pub wharf_salvage_activity: bool,
    pub wharf_salvage_mode: WharfSalvageMode,
    pub wharf_salvage_basis: WharfSalvageBasis,
    pub wharf_salvage_persistence: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfFixIntent {
    pub wharf_fix_operations: Vec<WharfOperation>,
    pub wharf_fix_salvage: WharfSalvage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfCategory {
    WharfCategoryEquivalence,
    WharfCategoryContainer,
    WharfCategoryTruncation,
    WharfCategoryTransport,
    WharfCategoryMetadata,
    WharfCategoryIndex,
    WharfCategoryPacket,
    WharfCategoryConfiguration,
    WharfCategoryTimeline,
    WharfSecondaryCategory,
    WharfSelectiveCategory,
    WharfRecodedCategory,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfPreservation {
    WharfExactPreservation,
    WharfPreservationPacket,
    WharfCodedPreservation,
    WharfDecodedPreservation,
    WharfPreservationLoss,
    WharfPreservationApproximation,
    WharfPreservationUncertainty,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfValidation {
    WharfValidationAbsence,
    WharfValidationSuccess,
    WharfValidationFailure,
    WharfValidationIndeterminacy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfRecovery {
    WharfFullRestoration,
    WharfPrefixRestoration,
    WharfDerivedRestoration,
    WharfLossyRestoration,
    WharfUnresolvedRestoration,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WharfDirective {
    #[default]
    WharfDirectiveAbsence,
    WharfDirectiveDump,
    WharfDirectiveExtraction,
    WharfStandardAnnex,
    WharfEfficiencyAnnex,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WharfTiming {
    pub wharf_timing_presentation: bool,
    pub wharf_timing_decoding: bool,
    pub wharf_timing_discard: bool,
    pub wharf_timing_tolerance: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfDossier {
    pub wharf_finding_kind: WharfFixKind,
    pub wharf_finding_category: WharfCategory,
    pub wharf_finding_preservation: WharfPreservation,
    pub wharf_finding_validation: WharfValidation,
    pub wharf_finding_restoration: WharfRecovery,
    pub wharf_finding_confidence: f64,
    pub wharf_finding_evidence: String,
    pub wharf_finding_offset: Option<u64>,
    pub wharf_finding_directive: WharfDirective,
    pub wharf_finding_timing: WharfTiming,
}
