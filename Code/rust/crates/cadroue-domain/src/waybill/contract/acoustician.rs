use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcousticianBand {
    pub acoustician_band_frequency: f64,
    pub acoustician_band_gain: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AcousticianGrain {
    AcousticianGrainWhite,
    AcousticianGrainVinyl,
    AcousticianGrainShellac,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcousticianLeveling {
    pub acoustician_leveling_target: f64,
    pub acoustician_leveling_peak: f64,
    pub acoustician_leveling_range: f64,
    pub acoustician_dual_switch: bool,
    pub acoustician_leveling_frame: f64,
    pub acoustician_leveling_gauss: f64,
    pub acoustician_leveling_gain: f64,
    pub acoustician_leveling_compress: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcousticianPassbandSetting {
    pub acoustician_passband_frequency: f64,
    pub acoustician_passband_stages: u8,
    pub acoustician_passband_poles: u8,
    pub acoustician_passband_resonance: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AcousticianStage {
    AcousticianStageVolume {
        acoustician_output_gain: f64,
    },
    AcousticianStageLoudness(AcousticianLeveling),
    AcousticianStageDynamics(AcousticianLeveling),
    AcousticianStageNoise {
        acoustician_output_reduction: f64,
        acoustician_output_threshold: f64,
        acoustician_output_track: bool,
        acoustician_output_grain: AcousticianGrain,
        acoustician_output_smoothness: f64,
        acoustician_output_adaptivity: f64,
        acoustician_output_residual: f64,
    },
    AcousticianStageHighpass(AcousticianPassbandSetting),
    AcousticianStageLowpass(AcousticianPassbandSetting),
    AcousticianStageEqualizer {
        acoustician_output_bands: Vec<AcousticianBand>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcousticianOutput {
    pub acoustician_output_activity: bool,
    pub acoustician_output_stage: AcousticianStage,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AcousticianIntent {
    pub acoustician_intent_steps: Vec<AcousticianOutput>,
    pub acoustician_intent_skip: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcousticianEntry {
    pub acoustician_entry_index: usize,
    pub acoustician_entry_output: AcousticianOutput,
}
