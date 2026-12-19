use alloc::vec::Vec;

pub const COLORIST_BASELINE_POINTS: [ColoristPoint; 2] = [
    ColoristPoint {
        colorist_point_input: 0.0,
        colorist_point_output: 0.0,
    },
    ColoristPoint {
        colorist_point_input: 1.0,
        colorist_point_output: 1.0,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColoristPoint {
    pub colorist_point_input: f64,
    pub colorist_point_output: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColoristBalanceMethod {
    ColoristMethodAverage,
    ColoristMethodExtremum,
    ColoristMethodMedian,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ColoristStage {
    ColoristStageBalance {
        colorist_stage_method: ColoristBalanceMethod,
        colorist_stage_saturation: f64,
    },
    ColoristStageManual {
        colorist_stage_saturation: f64,
        colorist_stage_red: f64,
        colorist_stage_green: f64,
        colorist_stage_blue: f64,
    },
    ColoristStageExposure {
        colorist_stage_value: f64,
    },
    ColoristStageBrightness {
        colorist_stage_value: f64,
    },
    ColoristStageContrast {
        colorist_stage_value: f64,
    },
    ColoristStageGamma {
        colorist_stage_gamma: f64,
        colorist_stage_red: f64,
        colorist_stage_green: f64,
        colorist_stage_blue: f64,
        colorist_stage_highlight: f64,
    },
    ColoristStageSaturation {
        colorist_stage_value: f64,
    },
    ColoristStageCurve {
        colorist_stage_master: Vec<ColoristPoint>,
        colorist_stage_red: Vec<ColoristPoint>,
        colorist_stage_green: Vec<ColoristPoint>,
        colorist_stage_blue: Vec<ColoristPoint>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColoristOutput {
    pub colorist_output_activity: bool,
    pub colorist_output_stage: ColoristStage,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColoristIntent {
    pub colorist_intent_steps: Vec<ColoristOutput>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColoristEffect {
    pub colorist_effect_stage: ColoristStage,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColoristEffects {
    pub colorist_effects_entries: Vec<ColoristEffect>,
}
