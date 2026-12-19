use alloc::vec::Vec;

use super::types::RegimenBalance;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegimenHistogram {
    pub regimen_histogram_master: [u32; 256],
    pub regimen_histogram_red: [u32; 256],
    pub regimen_histogram_green: [u32; 256],
    pub regimen_histogram_blue: [u32; 256],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenStage {
    RegimenStageBalance,
    RegimenStageExposure,
    RegimenStageBrightness,
    RegimenStageContrast,
    RegimenStageGamma,
    RegimenStageSaturation,
    RegimenStageCurve,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegimenExposure {
    pub regimen_exposure_activity: bool,
    pub regimen_exposure_value: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegimenTone {
    pub regimen_tone_activity: bool,
    pub regimen_tone_value: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegimenGamma {
    pub regimen_gamma_activity: bool,
    pub regimen_gamma_master: f64,
    pub regimen_gamma_red: f64,
    pub regimen_gamma_green: f64,
    pub regimen_gamma_blue: f64,
    pub regimen_gamma_highlight: f64,
}

pub(in crate::regimen) const REGIMEN_EXPOSURE_BOUNDS: [f64; 2] = [-3.0, 3.0];
pub(in crate::regimen) const REGIMEN_BRIGHTNESS_BOUNDS: [f64; 2] = [-100.0, 100.0];
pub(in crate::regimen) const REGIMEN_CONTRAST_BOUNDS: [f64; 2] = [0.0, 200.0];
pub(in crate::regimen) const REGIMEN_GAMMA_BOUNDS: [f64; 2] = [-100.0, 100.0];
pub(in crate::regimen) const REGIMEN_HIGHLIGHT_BOUNDS: [f64; 2] = [0.0, 100.0];
pub(in crate::regimen) const REGIMEN_SATURATION_BOUNDS: [f64; 2] = [0.0, 200.0];
pub(in crate::regimen) const REGIMEN_CURVE_BOUNDS: [f64; 2] = [0.0, 1.0];

pub(in crate::regimen) const REGIMEN_BASELINE_POINTS: [RegimenPoint; 2] = [
    RegimenPoint {
        regimen_point_id: [0; 16],
        regimen_point_input: 0.0,
        regimen_point_output: 0.0,
    },
    RegimenPoint {
        regimen_point_id: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
        regimen_point_input: 1.0,
        regimen_point_output: 1.0,
    },
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RegimenChannel {
    #[default]
    RegimenChannelMaster,
    RegimenChannelRed,
    RegimenChannelGreen,
    RegimenChannelBlue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegimenPoint {
    pub regimen_point_id: [u8; 16],
    pub regimen_point_input: f64,
    pub regimen_point_output: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegimenCurve {
    pub regimen_curve_activity: bool,
    pub regimen_curve_channel: RegimenChannel,
    pub regimen_curve_master: Vec<RegimenPoint>,
    pub regimen_curve_red: Vec<RegimenPoint>,
    pub regimen_curve_green: Vec<RegimenPoint>,
    pub regimen_curve_blue: Vec<RegimenPoint>,
}

impl Default for RegimenCurve {
    fn default() -> Self {
        Self {
            regimen_curve_activity: false,
            regimen_curve_channel: RegimenChannel::default(),
            regimen_curve_master: REGIMEN_BASELINE_POINTS.to_vec(),
            regimen_curve_red: REGIMEN_BASELINE_POINTS.to_vec(),
            regimen_curve_green: REGIMEN_BASELINE_POINTS.to_vec(),
            regimen_curve_blue: REGIMEN_BASELINE_POINTS.to_vec(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegimenColor {
    pub regimen_color_order: Vec<RegimenStage>,
    pub regimen_color_exposure: RegimenExposure,
    pub regimen_color_brightness: RegimenTone,
    pub regimen_color_contrast: RegimenTone,
    pub regimen_color_gamma: RegimenGamma,
    pub regimen_color_saturation: RegimenTone,
    pub regimen_color_curve: RegimenCurve,
}

pub(in crate::regimen) const REGIMEN_CANONICAL_STAGES: [RegimenStage; 7] = [
    RegimenStage::RegimenStageBalance,
    RegimenStage::RegimenStageExposure,
    RegimenStage::RegimenStageBrightness,
    RegimenStage::RegimenStageContrast,
    RegimenStage::RegimenStageGamma,
    RegimenStage::RegimenStageSaturation,
    RegimenStage::RegimenStageCurve,
];

pub(in crate::regimen) const REGIMEN_TONE_UNIT: RegimenTone = RegimenTone {
    regimen_tone_activity: false,
    regimen_tone_value: 100.0,
};

impl Default for RegimenColor {
    fn default() -> Self {
        Self {
            regimen_color_order: REGIMEN_CANONICAL_STAGES.to_vec(),
            regimen_color_exposure: RegimenExposure::default(),
            regimen_color_brightness: RegimenTone::default(),
            regimen_color_contrast: REGIMEN_TONE_UNIT,
            regimen_color_gamma: RegimenGamma::default(),
            regimen_color_saturation: REGIMEN_TONE_UNIT,
            regimen_color_curve: RegimenCurve::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegimenColorRetention {
    pub regimen_exposure_retention: Option<RegimenExposure>,
    pub regimen_brightness_retention: Option<RegimenTone>,
    pub regimen_contrast_retention: Option<RegimenTone>,
    pub regimen_gamma_retention: Option<RegimenGamma>,
    pub regimen_saturation_retention: Option<RegimenTone>,
    pub regimen_curve_retention: Option<RegimenCurve>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RegimenColorAction {
    RegimenColorExposure(f64),
    RegimenColorBrightness(f64),
    RegimenColorContrast(f64),
    RegimenColorSaturation(f64),
    RegimenColorGamma(usize, f64),
    RegimenGammaOrigin,
    RegimenCurveSelection(RegimenChannel),
    RegimenCurveInsertion {
        regimen_point_id: [u8; 16],
        regimen_point_input: f64,
        regimen_point_output: f64,
    },
    RegimenCurveMovement {
        regimen_point_id: [u8; 16],
        regimen_point_input: f64,
        regimen_point_output: f64,
    },
    RegimenCurveRemoval([u8; 16]),
    RegimenCurveClearance,
    RegimenCurveOrigin,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RegimenDraft {
    RegimenDraftBrightness {
        regimen_draft_activity: bool,
        regimen_draft_value: f64,
    },
    RegimenDraftContrast {
        regimen_draft_activity: bool,
        regimen_draft_value: f64,
    },
    RegimenDraftSaturation {
        regimen_draft_activity: bool,
        regimen_draft_value: f64,
    },
    RegimenDraftGamma {
        regimen_draft_activity: bool,
        regimen_draft_values: [f64; 5],
    },
    RegimenDraftBalance(RegimenBalance),
    RegimenDraftExposure {
        regimen_draft_activity: bool,
        regimen_draft_value: f64,
    },
    RegimenDraftCurve {
        regimen_draft_activity: bool,
        regimen_draft_curve: RegimenCurve,
    },
}
