use super::capability::regimen_capability_check;
use super::contract::{
    CropboxGesture, CropboxPlan, FramerRotation, RegimenFlag, RegimenOption, RegimenRefusal,
    RegimenSection, RegimenSlot, RegimenStanding, RegimenTurn, RegimenVerdict,
};
use super::session::{RegimenTab, regimen_retention_sync, regimen_value_update};

pub(super) fn regimen_revision_create(regimen_point_marker: Option<[u8; 16]>) -> RegimenVerdict {
    RegimenVerdict {
        regimen_standing_kind: RegimenStanding::RegimenStandingRevision,
        regimen_refusal_kind: None,
        regimen_point_marker,
    }
}

pub(super) fn regimen_parity_create() -> RegimenVerdict {
    RegimenVerdict {
        regimen_standing_kind: RegimenStanding::RegimenStandingParity,
        regimen_refusal_kind: None,
        regimen_point_marker: None,
    }
}

pub(super) fn regimen_refusal_create(regimen_refusal: RegimenRefusal) -> RegimenVerdict {
    RegimenVerdict {
        regimen_standing_kind: RegimenStanding::RegimenStandingParity,
        regimen_refusal_kind: Some(regimen_refusal),
        regimen_point_marker: None,
    }
}

pub(super) fn regimen_guard_check(regimen_tab: &RegimenTab) -> Option<RegimenVerdict> {
    if regimen_tab.regimen_access_guard {
        return Some(regimen_refusal_create(RegimenRefusal::RegimenRefusalAccess));
    }
    None
}

pub(super) fn regimen_section_enable(
    regimen_tab: &mut RegimenTab,
    regimen_section: RegimenSection,
    regimen_flag: bool,
) -> RegimenVerdict {
    if let Some(regimen_verdict) = regimen_guard_check(regimen_tab) {
        return regimen_verdict;
    }
    if regimen_flag && !regimen_capability_check(regimen_tab, regimen_section) {
        return regimen_refusal_create(RegimenRefusal::RegimenRefusalCapability);
    }
    let regimen_color = &mut regimen_tab.regimen_color;
    let regimen_alteration = match regimen_section {
        RegimenSection::RegimenSectionCrop => {
            let regimen_plan = &mut regimen_tab.regimen_plan;
            let mut regimen_alteration =
                regimen_value_update(&mut regimen_plan.cropbox_activation, regimen_flag);
            if !regimen_flag {
                regimen_alteration |=
                    regimen_value_update(&mut regimen_plan.cropbox_ratio_fixation, false);
                regimen_alteration |=
                    regimen_value_update(&mut regimen_plan.cropbox_ratio_tolerance, false);
                regimen_alteration |=
                    regimen_value_update(&mut regimen_plan.cropbox_ratio_width, 0);
                regimen_alteration |=
                    regimen_value_update(&mut regimen_plan.cropbox_ratio_height, 0);
            }
            regimen_alteration
        }
        RegimenSection::RegimenSectionSkip => {
            regimen_value_update(&mut regimen_tab.regimen_omission, regimen_flag)
        }
        RegimenSection::RegimenSectionBalance => regimen_value_update(
            &mut regimen_tab.regimen_balance.regimen_balance_activity,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionExposure => regimen_value_update(
            &mut regimen_color
                .regimen_color_exposure
                .regimen_exposure_activity,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionBrightness => regimen_value_update(
            &mut regimen_color.regimen_color_brightness.regimen_tone_activity,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionContrast => regimen_value_update(
            &mut regimen_color.regimen_color_contrast.regimen_tone_activity,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionGamma => regimen_value_update(
            &mut regimen_color.regimen_color_gamma.regimen_gamma_activity,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionSaturation => regimen_value_update(
            &mut regimen_color.regimen_color_saturation.regimen_tone_activity,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionCurve => regimen_value_update(
            &mut regimen_color.regimen_color_curve.regimen_curve_activity,
            regimen_flag,
        ),
    };
    regimen_retention_sync(regimen_tab, regimen_section);
    if regimen_alteration {
        regimen_revision_create(None)
    } else {
        regimen_parity_create()
    }
}

fn regimen_plan_update(
    regimen_tab: &mut RegimenTab,
    regimen_mutation: impl FnOnce(&RegimenTab, &mut CropboxPlan) -> Result<(), RegimenRefusal>,
) -> RegimenVerdict {
    if let Some(regimen_verdict) = regimen_guard_check(regimen_tab) {
        return regimen_verdict;
    }
    let mut regimen_plan = regimen_tab.regimen_plan;
    if let Err(regimen_refusal) = regimen_mutation(regimen_tab, &mut regimen_plan) {
        return regimen_refusal_create(regimen_refusal);
    }
    if regimen_plan == regimen_tab.regimen_plan {
        return regimen_parity_create();
    }
    regimen_tab.regimen_plan = regimen_plan;
    regimen_revision_create(None)
}

pub(super) fn regimen_inset_set(
    regimen_tab: &mut RegimenTab,
    regimen_slot: RegimenSlot,
    regimen_value: u32,
) -> RegimenVerdict {
    regimen_plan_update(regimen_tab, |regimen_state, regimen_plan| {
        if !regimen_state.regimen_capability.regimen_crop_capability {
            return Err(RegimenRefusal::RegimenRefusalCapability);
        }
        let regimen_width =
            u32::try_from(regimen_state.regimen_source.cropbox_source_width).unwrap_or(0);
        let regimen_height =
            u32::try_from(regimen_state.regimen_source.cropbox_source_height).unwrap_or(0);
        match regimen_slot {
            RegimenSlot::RegimenLeftSlot => {
                regimen_plan.cropbox_left_edge = regimen_edge_clamp(
                    regimen_value,
                    regimen_width,
                    regimen_plan.cropbox_right_edge,
                );
            }
            RegimenSlot::RegimenRightSlot => {
                regimen_plan.cropbox_right_edge = regimen_edge_clamp(
                    regimen_value,
                    regimen_width,
                    regimen_plan.cropbox_left_edge,
                );
            }
            RegimenSlot::RegimenTopSlot => {
                regimen_plan.cropbox_top_edge = regimen_edge_clamp(
                    regimen_value,
                    regimen_height,
                    regimen_plan.cropbox_bottom_edge,
                );
            }
            RegimenSlot::RegimenBottomSlot => {
                regimen_plan.cropbox_bottom_edge = regimen_edge_clamp(
                    regimen_value,
                    regimen_height,
                    regimen_plan.cropbox_top_edge,
                );
            }
        }
        Ok(())
    })
}

pub(super) fn regimen_ratio_set(
    regimen_tab: &mut RegimenTab,
    regimen_width: u32,
    regimen_height: u32,
) -> RegimenVerdict {
    regimen_option_select(
        regimen_tab,
        RegimenOption::RegimenOptionRatio(regimen_width, regimen_height),
    )
}

pub(super) fn regimen_option_select(
    regimen_tab: &mut RegimenTab,
    regimen_option: RegimenOption,
) -> RegimenVerdict {
    regimen_plan_update(regimen_tab, |regimen_state, regimen_plan| {
        match regimen_option {
            RegimenOption::RegimenOptionRatio(regimen_width, regimen_height) => {
                if !regimen_state.regimen_capability.regimen_crop_capability {
                    return Err(RegimenRefusal::RegimenRefusalCapability);
                }
                regimen_plan.cropbox_ratio_width = regimen_width;
                regimen_plan.cropbox_ratio_height = regimen_height;
            }
            RegimenOption::RegimenOptionTurn(regimen_turn) => {
                if !regimen_state.regimen_capability.regimen_rotation_capability {
                    return Err(RegimenRefusal::RegimenRefusalCapability);
                }
                regimen_plan.cropbox_rotation = match regimen_turn {
                    RegimenTurn::RegimenTurnAbsence => FramerRotation::FramerRotationAbsence,
                    RegimenTurn::RegimenTurnQuarter => FramerRotation::FramerClockwiseRotation,
                    RegimenTurn::RegimenTurnHalf => FramerRotation::FramerRotationHalf,
                    RegimenTurn::RegimenTurnReverse => {
                        FramerRotation::FramerCounterclockwiseRotation
                    }
                };
            }
            RegimenOption::RegimenOptionOrigin => {
                regimen_plan.cropbox_left_edge = 0;
                regimen_plan.cropbox_top_edge = 0;
                regimen_plan.cropbox_right_edge = 0;
                regimen_plan.cropbox_bottom_edge = 0;
            }
        }
        Ok(())
    })
}

pub(super) fn regimen_flag_change(
    regimen_tab: &mut RegimenTab,
    regimen_flag: RegimenFlag,
    regimen_value: bool,
) -> RegimenVerdict {
    regimen_plan_update(regimen_tab, |regimen_state, regimen_plan| {
        match regimen_flag {
            RegimenFlag::RegimenFlagFixation | RegimenFlag::RegimenFlagTolerance => {
                if !regimen_state.regimen_capability.regimen_crop_capability {
                    return Err(RegimenRefusal::RegimenRefusalCapability);
                }
                if regimen_flag == RegimenFlag::RegimenFlagFixation {
                    regimen_plan.cropbox_ratio_fixation = regimen_value;
                } else {
                    regimen_plan.cropbox_ratio_tolerance = regimen_value;
                }
            }
            RegimenFlag::RegimenHorizontalFlag | RegimenFlag::RegimenVerticalFlag => {
                if !regimen_state.regimen_capability.regimen_flip_capability {
                    return Err(RegimenRefusal::RegimenRefusalCapability);
                }
                if regimen_flag == RegimenFlag::RegimenHorizontalFlag {
                    regimen_plan.cropbox_horizontal_flip = regimen_value;
                } else {
                    regimen_plan.cropbox_vertical_flip = regimen_value;
                }
            }
        }
        Ok(())
    })
}

pub(super) fn regimen_crop_draw(
    regimen_tab: &mut RegimenTab,
    regimen_gesture: CropboxGesture,
) -> RegimenVerdict {
    regimen_plan_update(regimen_tab, |regimen_state, regimen_plan| {
        if !regimen_state.regimen_capability.regimen_crop_capability {
            return Err(RegimenRefusal::RegimenRefusalCapability);
        }
        let regimen_source = regimen_state.regimen_source;
        if !regimen_source.cropbox_source_video
            || regimen_source.cropbox_source_width <= 0
            || regimen_source.cropbox_source_height <= 0
        {
            return Err(RegimenRefusal::RegimenRefusalSource);
        }
        let (regimen_abscissa, regimen_top, regimen_width, regimen_height) =
            regimen_crop_resolve(regimen_source, *regimen_plan, regimen_gesture);
        regimen_plan.cropbox_activation = true;
        regimen_plan.cropbox_left_edge = u32::try_from(regimen_abscissa).unwrap_or(0);
        regimen_plan.cropbox_top_edge = u32::try_from(regimen_top).unwrap_or(0);
        regimen_plan.cropbox_right_edge = u32::try_from(
            regimen_source
                .cropbox_source_width
                .saturating_sub(regimen_abscissa)
                .saturating_sub(regimen_width),
        )
        .unwrap_or(0);
        regimen_plan.cropbox_bottom_edge = u32::try_from(
            regimen_source
                .cropbox_source_height
                .saturating_sub(regimen_top)
                .saturating_sub(regimen_height),
        )
        .unwrap_or(0);
        Ok(())
    })
}

fn regimen_crop_resolve(
    regimen_source: super::contract::CropboxSource,
    regimen_plan: CropboxPlan,
    regimen_gesture: CropboxGesture,
) -> (i32, i32, i32, i32) {
    let regimen_bounds = regimen_gesture.cropbox_gesture_bounds;
    let regimen_source_width = regimen_source.cropbox_source_width;
    let regimen_source_height = regimen_source.cropbox_source_height;
    let mut regimen_width = regimen_bounds
        .cropbox_bound_width
        .clamp(1, regimen_source_width);
    let mut regimen_height = regimen_bounds
        .cropbox_bound_height
        .clamp(1, regimen_source_height);
    if regimen_plan.cropbox_ratio_fixation
        && regimen_plan.cropbox_ratio_width > 0
        && regimen_plan.cropbox_ratio_height > 0
    {
        let regimen_ratio_width = i64::from(regimen_plan.cropbox_ratio_width);
        let regimen_ratio_height = i64::from(regimen_plan.cropbox_ratio_height);
        if regimen_gesture.cropbox_gesture_axis == 1
            && let Some(regimen_value) = i64::from(regimen_width)
                .saturating_mul(regimen_ratio_height)
                .checked_div(regimen_ratio_width)
        {
            regimen_height = regimen_value.clamp(1, i64::from(regimen_source_height)) as i32;
        } else if regimen_gesture.cropbox_gesture_axis == 2
            && let Some(regimen_value) = i64::from(regimen_height)
                .saturating_mul(regimen_ratio_width)
                .checked_div(regimen_ratio_height)
        {
            regimen_width = regimen_value.clamp(1, i64::from(regimen_source_width)) as i32;
        }
    }
    let (regimen_abscissa, regimen_width) = if regimen_gesture.cropbox_horizontal_anchor > 0 {
        let regimen_right = regimen_bounds
            .cropbox_bound_abscissa
            .saturating_add(regimen_bounds.cropbox_bound_width)
            .clamp(1, regimen_source_width);
        let regimen_span = regimen_width.clamp(1, regimen_right);
        (regimen_right.saturating_sub(regimen_span), regimen_span)
    } else {
        let regimen_abscissa = regimen_bounds
            .cropbox_bound_abscissa
            .clamp(0, regimen_source_width.saturating_sub(1));
        (
            regimen_abscissa,
            regimen_width.clamp(1, regimen_source_width.saturating_sub(regimen_abscissa)),
        )
    };
    let (regimen_top, regimen_height) = if regimen_gesture.cropbox_vertical_anchor > 0 {
        let regimen_bottom = regimen_bounds
            .cropbox_bound_ordinate
            .saturating_add(regimen_bounds.cropbox_bound_height)
            .clamp(1, regimen_source_height);
        let regimen_span = regimen_height.clamp(1, regimen_bottom);
        (regimen_bottom.saturating_sub(regimen_span), regimen_span)
    } else {
        let regimen_top = regimen_bounds
            .cropbox_bound_ordinate
            .clamp(0, regimen_source_height.saturating_sub(1));
        (
            regimen_top,
            regimen_height.clamp(1, regimen_source_height.saturating_sub(regimen_top)),
        )
    };
    (regimen_abscissa, regimen_top, regimen_width, regimen_height)
}

fn regimen_edge_clamp(regimen_value: u32, regimen_extent: u32, regimen_margin: u32) -> u32 {
    if regimen_extent == 0 {
        return regimen_value;
    }
    regimen_value.min(
        regimen_extent
            .saturating_sub(regimen_margin)
            .saturating_sub(1),
    )
}

pub(super) fn regimen_value_clamp(regimen_value: f64, regimen_bounds: [f64; 2]) -> f64 {
    let [regimen_minimum, regimen_maximum] = regimen_bounds;
    regimen_value.clamp(regimen_minimum, regimen_maximum)
}
