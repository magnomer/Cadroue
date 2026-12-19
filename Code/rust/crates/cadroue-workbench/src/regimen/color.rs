use super::capability::regimen_capability_check;
use super::contract::{
    FramerEdges, FramerFlip, FramerIntent, REGIMEN_BASELINE_POINTS, REGIMEN_BRIGHTNESS_BOUNDS,
    REGIMEN_CONTRAST_BOUNDS, REGIMEN_CURVE_BOUNDS, REGIMEN_EXPOSURE_BOUNDS, REGIMEN_GAMMA_BOUNDS,
    REGIMEN_HIGHLIGHT_BOUNDS, REGIMEN_SATURATION_BOUNDS, RegimenBalance, RegimenChannel,
    RegimenColorAction, RegimenCurve, RegimenDraft, RegimenGamma, RegimenPoint, RegimenRefusal,
    RegimenSection, RegimenStage, RegimenVerdict,
};
use super::course::{
    regimen_guard_check, regimen_parity_create, regimen_refusal_create, regimen_revision_create,
    regimen_value_clamp,
};
use super::session::{RegimenTab, regimen_persistence_sync, regimen_value_update};
use alloc::vec::Vec;

fn regimen_points_sort(regimen_points: &mut [RegimenPoint]) {
    regimen_points.sort_by(|regimen_first_point, regimen_second_point| {
        regimen_first_point
            .regimen_point_input
            .total_cmp(&regimen_second_point.regimen_point_input)
    });
}

pub(super) fn regimen_color_apply(
    regimen_tab: &mut RegimenTab,
    regimen_action: RegimenColorAction,
) -> RegimenVerdict {
    if let Some(regimen_verdict) = regimen_guard_check(regimen_tab) {
        return regimen_verdict;
    }
    let regimen_section = match &regimen_action {
        RegimenColorAction::RegimenColorExposure(_) => RegimenSection::RegimenSectionExposure,
        RegimenColorAction::RegimenColorBrightness(_) => RegimenSection::RegimenSectionBrightness,
        RegimenColorAction::RegimenColorContrast(_) => RegimenSection::RegimenSectionContrast,
        RegimenColorAction::RegimenColorSaturation(_) => RegimenSection::RegimenSectionSaturation,
        RegimenColorAction::RegimenColorGamma(_, _) | RegimenColorAction::RegimenGammaOrigin => {
            RegimenSection::RegimenSectionGamma
        }
        RegimenColorAction::RegimenCurveSelection(_)
        | RegimenColorAction::RegimenCurveInsertion { .. }
        | RegimenColorAction::RegimenCurveMovement { .. }
        | RegimenColorAction::RegimenCurveRemoval(_)
        | RegimenColorAction::RegimenCurveClearance
        | RegimenColorAction::RegimenCurveOrigin => RegimenSection::RegimenSectionCurve,
    };
    if !regimen_capability_check(regimen_tab, regimen_section) {
        return regimen_refusal_create(RegimenRefusal::RegimenRefusalCapability);
    }
    let (regimen_alteration, regimen_marker) =
        match regimen_color_update(&mut regimen_tab.regimen_color, regimen_action) {
            Ok(regimen_outcome) => regimen_outcome,
            Err(regimen_verdict) => return regimen_verdict,
        };
    if !regimen_alteration {
        return regimen_parity_create();
    }
    regimen_persistence_sync(regimen_tab);
    regimen_revision_create(regimen_marker)
}

fn regimen_color_update(
    regimen_color: &mut super::contract::RegimenColor,
    regimen_action: RegimenColorAction,
) -> Result<(bool, Option<[u8; 16]>), RegimenVerdict> {
    let mut regimen_marker = None;
    let regimen_alteration = match regimen_action {
        RegimenColorAction::RegimenColorExposure(regimen_value) => regimen_value_update(
            &mut regimen_color.regimen_color_exposure.regimen_exposure_value,
            regimen_value_clamp(regimen_value, REGIMEN_EXPOSURE_BOUNDS),
        ),
        RegimenColorAction::RegimenColorBrightness(regimen_value) => regimen_value_update(
            &mut regimen_color.regimen_color_brightness.regimen_tone_value,
            regimen_value_clamp(regimen_value, REGIMEN_BRIGHTNESS_BOUNDS),
        ),
        RegimenColorAction::RegimenColorContrast(regimen_value) => regimen_value_update(
            &mut regimen_color.regimen_color_contrast.regimen_tone_value,
            regimen_value_clamp(regimen_value, REGIMEN_CONTRAST_BOUNDS),
        ),
        RegimenColorAction::RegimenColorSaturation(regimen_value) => regimen_value_update(
            &mut regimen_color.regimen_color_saturation.regimen_tone_value,
            regimen_value_clamp(regimen_value, REGIMEN_SATURATION_BOUNDS),
        ),
        RegimenColorAction::RegimenColorGamma(regimen_slot, regimen_value) => {
            let regimen_bounds = if regimen_slot == 4 {
                REGIMEN_HIGHLIGHT_BOUNDS
            } else {
                REGIMEN_GAMMA_BOUNDS
            };
            let regimen_limit = regimen_value_clamp(regimen_value, regimen_bounds);
            let regimen_target = match regimen_slot {
                0 => &mut regimen_color.regimen_color_gamma.regimen_gamma_master,
                1 => &mut regimen_color.regimen_color_gamma.regimen_gamma_red,
                2 => &mut regimen_color.regimen_color_gamma.regimen_gamma_green,
                3 => &mut regimen_color.regimen_color_gamma.regimen_gamma_blue,
                4 => &mut regimen_color.regimen_color_gamma.regimen_gamma_highlight,
                _ => return Err(regimen_refusal_create(RegimenRefusal::RegimenRefusalInput)),
            };
            regimen_value_update(regimen_target, regimen_limit)
        }
        RegimenColorAction::RegimenGammaOrigin => {
            let regimen_gamma = RegimenGamma {
                regimen_gamma_activity: regimen_color.regimen_color_gamma.regimen_gamma_activity,
                ..RegimenGamma::default()
            };
            regimen_value_update(&mut regimen_color.regimen_color_gamma, regimen_gamma)
        }
        RegimenColorAction::RegimenCurveSelection(regimen_channel) => regimen_value_update(
            &mut regimen_color.regimen_color_curve.regimen_curve_channel,
            regimen_channel,
        ),
        RegimenColorAction::RegimenCurveInsertion {
            regimen_point_id,
            regimen_point_input,
            regimen_point_output,
        } => {
            let regimen_points = regimen_points_read(&mut regimen_color.regimen_color_curve);
            if regimen_points
                .iter()
                .any(|regimen_item| regimen_item.regimen_point_id == regimen_point_id)
            {
                return Err(regimen_refusal_create(RegimenRefusal::RegimenRefusalInput));
            }
            let regimen_point_input =
                regimen_value_clamp(regimen_point_input, REGIMEN_CURVE_BOUNDS);
            let regimen_point_output =
                regimen_value_clamp(regimen_point_output, REGIMEN_CURVE_BOUNDS);
            regimen_points.push(RegimenPoint {
                regimen_point_id,
                regimen_point_input,
                regimen_point_output,
            });
            regimen_points_sort(regimen_points);
            regimen_marker = Some(regimen_point_id);
            true
        }
        RegimenColorAction::RegimenCurveMovement {
            regimen_point_id,
            regimen_point_input,
            regimen_point_output,
        } => {
            let regimen_point_input =
                regimen_value_clamp(regimen_point_input, REGIMEN_CURVE_BOUNDS);
            let regimen_point_output =
                regimen_value_clamp(regimen_point_output, REGIMEN_CURVE_BOUNDS);
            let regimen_points = regimen_points_read(&mut regimen_color.regimen_color_curve);
            if let Some(regimen_point) = regimen_points
                .iter_mut()
                .find(|regimen_item| regimen_item.regimen_point_id == regimen_point_id)
            {
                let regimen_alteration = regimen_point.regimen_point_input != regimen_point_input
                    || regimen_point.regimen_point_output != regimen_point_output;
                regimen_point.regimen_point_input = regimen_point_input;
                regimen_point.regimen_point_output = regimen_point_output;
                regimen_points_sort(regimen_points);
                regimen_marker = Some(regimen_point_id);
                regimen_alteration
            } else {
                false
            }
        }
        RegimenColorAction::RegimenCurveRemoval(regimen_point_id) => {
            let regimen_points = regimen_points_read(&mut regimen_color.regimen_color_curve);
            let regimen_count = regimen_points.len();
            regimen_points.retain(|regimen_item| regimen_item.regimen_point_id != regimen_point_id);
            regimen_points.len() != regimen_count
        }
        RegimenColorAction::RegimenCurveClearance => {
            let regimen_points = regimen_points_read(&mut regimen_color.regimen_color_curve);
            if regimen_points.as_slice() == REGIMEN_BASELINE_POINTS {
                false
            } else {
                regimen_points.clear();
                regimen_points.extend_from_slice(&REGIMEN_BASELINE_POINTS);
                true
            }
        }
        RegimenColorAction::RegimenCurveOrigin => {
            let regimen_curve = RegimenCurve {
                regimen_curve_activity: regimen_color.regimen_color_curve.regimen_curve_activity,
                ..RegimenCurve::default()
            };
            regimen_value_update(&mut regimen_color.regimen_color_curve, regimen_curve)
        }
    };
    Ok((regimen_alteration, regimen_marker))
}

pub(super) fn regimen_work_resolve(
    regimen_tab: &RegimenTab,
) -> (FramerIntent, Option<RegimenBalance>) {
    if regimen_tab.regimen_omission {
        return (FramerIntent::default(), None);
    }
    let regimen_plan = regimen_tab.regimen_plan;
    let regimen_intent = FramerIntent {
        framer_intent_edges: if regimen_plan.cropbox_activation {
            FramerEdges {
                framer_left_edge: regimen_plan.cropbox_left_edge,
                framer_top_edge: regimen_plan.cropbox_top_edge,
                framer_right_edge: regimen_plan.cropbox_right_edge,
                framer_bottom_edge: regimen_plan.cropbox_bottom_edge,
            }
        } else {
            FramerEdges::default()
        },
        framer_intent_rotation: regimen_plan.cropbox_rotation,
        framer_intent_flip: FramerFlip {
            framer_horizontal_flip: regimen_plan.cropbox_horizontal_flip,
            framer_vertical_flip: regimen_plan.cropbox_vertical_flip,
        },
    };
    let regimen_balance = regimen_tab
        .regimen_balance
        .regimen_balance_activity
        .then_some(regimen_tab.regimen_balance);
    (regimen_intent, regimen_balance)
}

pub(super) fn regimen_color_resolve(regimen_tab: &RegimenTab) -> Vec<RegimenDraft> {
    if regimen_tab.regimen_omission {
        return Vec::new();
    }
    let mut regimen_drafts =
        Vec::with_capacity(regimen_tab.regimen_color.regimen_color_order.len());
    for &regimen_stage in &regimen_tab.regimen_color.regimen_color_order {
        match regimen_stage {
            RegimenStage::RegimenStageBalance => {
                if regimen_tab.regimen_balance.regimen_balance_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftBalance(
                        regimen_tab.regimen_balance,
                    ));
                }
            }
            RegimenStage::RegimenStageExposure => {
                let regimen_exposure = regimen_tab.regimen_color.regimen_color_exposure;
                if regimen_exposure.regimen_exposure_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftExposure {
                        regimen_draft_activity: true,
                        regimen_draft_value: regimen_exposure.regimen_exposure_value,
                    });
                }
            }
            RegimenStage::RegimenStageBrightness => {
                let regimen_brightness = regimen_tab.regimen_color.regimen_color_brightness;
                if regimen_brightness.regimen_tone_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftBrightness {
                        regimen_draft_activity: true,
                        regimen_draft_value: regimen_brightness.regimen_tone_value,
                    });
                }
            }
            RegimenStage::RegimenStageContrast => {
                let regimen_contrast = regimen_tab.regimen_color.regimen_color_contrast;
                if regimen_contrast.regimen_tone_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftContrast {
                        regimen_draft_activity: true,
                        regimen_draft_value: regimen_contrast.regimen_tone_value,
                    });
                }
            }
            RegimenStage::RegimenStageGamma => {
                let regimen_gamma = regimen_tab.regimen_color.regimen_color_gamma;
                if regimen_gamma.regimen_gamma_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftGamma {
                        regimen_draft_activity: true,
                        regimen_draft_values: [
                            regimen_gamma.regimen_gamma_master,
                            regimen_gamma.regimen_gamma_red,
                            regimen_gamma.regimen_gamma_green,
                            regimen_gamma.regimen_gamma_blue,
                            regimen_gamma.regimen_gamma_highlight,
                        ],
                    });
                }
            }
            RegimenStage::RegimenStageSaturation => {
                let regimen_saturation = regimen_tab.regimen_color.regimen_color_saturation;
                if regimen_saturation.regimen_tone_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftSaturation {
                        regimen_draft_activity: true,
                        regimen_draft_value: regimen_saturation.regimen_tone_value,
                    });
                }
            }
            RegimenStage::RegimenStageCurve => {
                let regimen_curve = &regimen_tab.regimen_color.regimen_color_curve;
                if regimen_curve.regimen_curve_activity {
                    regimen_drafts.push(RegimenDraft::RegimenDraftCurve {
                        regimen_draft_activity: true,
                        regimen_draft_curve: regimen_curve.clone(),
                    });
                }
            }
        }
    }
    regimen_drafts
}

fn regimen_points_read(regimen_curve: &mut RegimenCurve) -> &mut Vec<RegimenPoint> {
    match regimen_curve.regimen_curve_channel {
        RegimenChannel::RegimenChannelMaster => &mut regimen_curve.regimen_curve_master,
        RegimenChannel::RegimenChannelRed => &mut regimen_curve.regimen_curve_red,
        RegimenChannel::RegimenChannelGreen => &mut regimen_curve.regimen_curve_green,
        RegimenChannel::RegimenChannelBlue => &mut regimen_curve.regimen_curve_blue,
    }
}
