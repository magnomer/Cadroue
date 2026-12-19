use alloc::vec::Vec;

use crate::waybill::contract::{
    COLORIST_BASELINE_POINTS, ColoristEffect, ColoristEffects, ColoristIntent, ColoristPoint,
    ColoristStage,
};

fn colorist_baseline_check(colorist_points: &[ColoristPoint]) -> bool {
    colorist_points == COLORIST_BASELINE_POINTS
}

pub(super) fn colorist_intent_resolve(colorist_intent: &ColoristIntent) -> ColoristEffects {
    let mut colorist_entries = Vec::new();

    for colorist_output in &colorist_intent.colorist_intent_steps {
        if !colorist_output.colorist_output_activity {
            continue;
        }
        let colorist_effect_stage = match &colorist_output.colorist_output_stage {
            ColoristStage::ColoristStageBalance {
                colorist_stage_method,
                colorist_stage_saturation,
            } => ColoristStage::ColoristStageBalance {
                colorist_stage_method: *colorist_stage_method,
                colorist_stage_saturation: colorist_stage_saturation / 100.0,
            },
            ColoristStage::ColoristStageManual {
                colorist_stage_saturation,
                colorist_stage_red,
                colorist_stage_green,
                colorist_stage_blue,
            } if !(*colorist_stage_saturation == 100.0
                && *colorist_stage_red == 1.0
                && *colorist_stage_green == 1.0
                && *colorist_stage_blue == 1.0) =>
            {
                ColoristStage::ColoristStageManual {
                    colorist_stage_saturation: colorist_stage_saturation / 100.0,
                    colorist_stage_red: *colorist_stage_red,
                    colorist_stage_green: *colorist_stage_green,
                    colorist_stage_blue: *colorist_stage_blue,
                }
            }
            ColoristStage::ColoristStageExposure {
                colorist_stage_value,
            } if *colorist_stage_value != 0.0 => ColoristStage::ColoristStageExposure {
                colorist_stage_value: *colorist_stage_value,
            },
            ColoristStage::ColoristStageBrightness {
                colorist_stage_value,
            } if *colorist_stage_value != 0.0 => ColoristStage::ColoristStageBrightness {
                colorist_stage_value: colorist_stage_value * 0.005,
            },
            ColoristStage::ColoristStageContrast {
                colorist_stage_value,
            } if *colorist_stage_value != 100.0 => ColoristStage::ColoristStageContrast {
                colorist_stage_value: colorist_stage_value / 100.0,
            },
            ColoristStage::ColoristStageGamma {
                colorist_stage_gamma,
                colorist_stage_red,
                colorist_stage_green,
                colorist_stage_blue,
                colorist_stage_highlight,
            } if !(*colorist_stage_gamma == 0.0
                && *colorist_stage_red == 0.0
                && *colorist_stage_green == 0.0
                && *colorist_stage_blue == 0.0
                && *colorist_stage_highlight == 0.0) =>
            {
                ColoristStage::ColoristStageGamma {
                    colorist_stage_gamma: libm::pow(10.0, colorist_stage_gamma / 100.0),
                    colorist_stage_red: libm::pow(10.0, colorist_stage_red / 100.0),
                    colorist_stage_green: libm::pow(10.0, colorist_stage_green / 100.0),
                    colorist_stage_blue: libm::pow(10.0, colorist_stage_blue / 100.0),
                    colorist_stage_highlight: 1.0 - colorist_stage_highlight / 100.0,
                }
            }
            ColoristStage::ColoristStageSaturation {
                colorist_stage_value,
            } if *colorist_stage_value != 100.0 => ColoristStage::ColoristStageSaturation {
                colorist_stage_value: colorist_stage_value / 100.0,
            },
            ColoristStage::ColoristStageCurve {
                colorist_stage_master,
                colorist_stage_red,
                colorist_stage_green,
                colorist_stage_blue,
            } if !(colorist_baseline_check(colorist_stage_master)
                && colorist_baseline_check(colorist_stage_red)
                && colorist_baseline_check(colorist_stage_green)
                && colorist_baseline_check(colorist_stage_blue)) =>
            {
                ColoristStage::ColoristStageCurve {
                    colorist_stage_master: colorist_stage_master.clone(),
                    colorist_stage_red: colorist_stage_red.clone(),
                    colorist_stage_green: colorist_stage_green.clone(),
                    colorist_stage_blue: colorist_stage_blue.clone(),
                }
            }
            _ => continue,
        };
        colorist_entries.push(ColoristEffect {
            colorist_effect_stage,
        });
    }

    ColoristEffects {
        colorist_effects_entries: colorist_entries,
    }
}
