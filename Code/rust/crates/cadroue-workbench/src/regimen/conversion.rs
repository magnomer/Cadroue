use alloc::{string::String, vec::Vec};

use cadroue_application::regimen::contract::{
    RegimenBalanceMethod as RegimenUnitMethod, RegimenFrameOrder, RegimenFrameTiming,
    RegimenHistogram as RegimenUnitHistogram,
};
use cadroue_application::vault::contract::{
    VaultBalance, VaultBalanceMethod, VaultChannel, VaultColor, VaultColorStage, VaultCropPlan,
    VaultCurve, VaultCurvePoint, VaultEditDraft, VaultEditEntry, VaultExposure, VaultFailure,
    VaultGamma, VaultRotation, VaultTone,
};

use super::contract::{
    CropboxPlan, FramerRotation, RegimenBalance, RegimenBalanceMethod, RegimenChannel,
    RegimenColor, RegimenCurve, RegimenExposure, RegimenGamma, RegimenHistogram, RegimenPoint,
    RegimenStage, RegimenTone,
};
use super::session::RegimenTab;

pub(super) type RegimenLoadedEntry = (
    Option<CropboxPlan>,
    Option<bool>,
    Option<RegimenBalance>,
    Option<RegimenColor>,
);

pub(super) fn regimen_method_convert(regimen_method: RegimenBalanceMethod) -> RegimenUnitMethod {
    match regimen_method {
        RegimenBalanceMethod::RegimenBalanceAverage => RegimenUnitMethod::RegimenBalanceAverage,
        RegimenBalanceMethod::RegimenBalanceExtremum => RegimenUnitMethod::RegimenBalanceExtremum,
        RegimenBalanceMethod::RegimenBalanceMedian => RegimenUnitMethod::RegimenBalanceMedian,
        RegimenBalanceMethod::RegimenBalanceManual => RegimenUnitMethod::RegimenBalanceManual,
    }
}

pub(super) fn regimen_histogram_convert(
    regimen_histogram: RegimenUnitHistogram,
) -> RegimenHistogram {
    RegimenHistogram {
        regimen_histogram_master: regimen_histogram.regimen_histogram_master,
        regimen_histogram_red: regimen_histogram.regimen_histogram_red,
        regimen_histogram_green: regimen_histogram.regimen_histogram_green,
        regimen_histogram_blue: regimen_histogram.regimen_histogram_blue,
    }
}

pub(super) fn regimen_order_build<'frame>(
    regimen_encoder: &'frame str,
    regimen_source: &'frame str,
    regimen_cursor: f64,
    regimen_region: Option<(f64, f64)>,
) -> RegimenFrameOrder<'frame> {
    RegimenFrameOrder {
        regimen_frame_encoder: regimen_encoder,
        regimen_frame_source: regimen_source,
        regimen_frame_cursor: regimen_cursor,
        regimen_frame_region: regimen_region,
        regimen_frame_timing: RegimenFrameTiming {
            regimen_frame_slice: 20,
            regimen_frame_timeout: 5_000,
            regimen_frame_drain: 2_000,
        },
    }
}

pub(super) fn regimen_failure_format(regimen_failure: VaultFailure) -> String {
    match regimen_failure {
        VaultFailure::VaultPathFailure(regimen_message)
        | VaultFailure::VaultStorageFailure(regimen_message) => regimen_message,
        VaultFailure::VaultInvalidFailure => String::from("Edit record is invalid."),
        VaultFailure::VaultCorruptFailure => String::from("Edit record is corrupt."),
    }
}

pub(super) fn regimen_edit_read(regimen_entry: VaultEditEntry) -> RegimenLoadedEntry {
    (
        regimen_entry.vault_edit_crop.map(regimen_crop_read),
        regimen_entry.vault_edit_omission,
        regimen_entry.vault_edit_balance.map(regimen_balance_read),
        regimen_entry.vault_edit_color.map(regimen_color_read),
    )
}

pub(super) fn regimen_edit_build(regimen_tab: &RegimenTab) -> VaultEditEntry {
    VaultEditEntry {
        vault_edit_crop: Some(regimen_crop_build(&regimen_tab.regimen_plan)),
        vault_edit_omission: Some(regimen_tab.regimen_omission),
        vault_edit_balance: Some(regimen_balance_build(regimen_tab.regimen_balance)),
        vault_edit_color: Some(regimen_color_build(&regimen_tab.regimen_color)),
        vault_edit_duration: regimen_tab.regimen_duration,
    }
}

pub(super) fn regimen_draft_build(
    regimen_tab: &RegimenTab,
    regimen_color: Option<&RegimenColor>,
) -> VaultEditDraft {
    VaultEditDraft {
        vault_draft_crop: regimen_tab
            .regimen_retention
            .cropbox_crop_retention
            .then(|| regimen_crop_build(&regimen_tab.regimen_plan)),
        vault_draft_omission: regimen_tab
            .regimen_retention
            .cropbox_skip_retention
            .then_some(regimen_tab.regimen_omission),
        vault_draft_balance: regimen_tab
            .regimen_balance_retention
            .map(regimen_balance_build),
        vault_draft_color: regimen_color.map(regimen_color_build),
        vault_draft_duration: None,
    }
}

fn regimen_crop_read(regimen_plan: VaultCropPlan) -> CropboxPlan {
    CropboxPlan {
        cropbox_left_edge: regimen_plan.vault_left_edge,
        cropbox_top_edge: regimen_plan.vault_top_edge,
        cropbox_right_edge: regimen_plan.vault_right_edge,
        cropbox_bottom_edge: regimen_plan.vault_bottom_edge,
        cropbox_rotation: match regimen_plan.vault_crop_rotation {
            VaultRotation::VaultRotationAbsence => FramerRotation::FramerRotationAbsence,
            VaultRotation::VaultClockwiseRotation => FramerRotation::FramerClockwiseRotation,
            VaultRotation::VaultRotationHalf => FramerRotation::FramerRotationHalf,
            VaultRotation::VaultCounterclockwiseRotation => {
                FramerRotation::FramerCounterclockwiseRotation
            }
        },
        cropbox_horizontal_flip: regimen_plan.vault_horizontal_flip,
        cropbox_vertical_flip: regimen_plan.vault_vertical_flip,
        cropbox_activation: regimen_plan.vault_crop_activation,
        cropbox_ratio_fixation: regimen_plan.vault_ratio_fixation,
        cropbox_ratio_tolerance: regimen_plan.vault_ratio_tolerance,
        cropbox_ratio_width: regimen_plan.vault_ratio_width,
        cropbox_ratio_height: regimen_plan.vault_ratio_height,
    }
}

fn regimen_crop_build(regimen_plan: &CropboxPlan) -> VaultCropPlan {
    VaultCropPlan {
        vault_left_edge: regimen_plan.cropbox_left_edge,
        vault_top_edge: regimen_plan.cropbox_top_edge,
        vault_right_edge: regimen_plan.cropbox_right_edge,
        vault_bottom_edge: regimen_plan.cropbox_bottom_edge,
        vault_crop_rotation: match regimen_plan.cropbox_rotation {
            FramerRotation::FramerRotationAbsence => VaultRotation::VaultRotationAbsence,
            FramerRotation::FramerClockwiseRotation => VaultRotation::VaultClockwiseRotation,
            FramerRotation::FramerRotationHalf => VaultRotation::VaultRotationHalf,
            FramerRotation::FramerCounterclockwiseRotation => {
                VaultRotation::VaultCounterclockwiseRotation
            }
        },
        vault_horizontal_flip: regimen_plan.cropbox_horizontal_flip,
        vault_vertical_flip: regimen_plan.cropbox_vertical_flip,
        vault_crop_activation: regimen_plan.cropbox_activation,
        vault_ratio_fixation: regimen_plan.cropbox_ratio_fixation,
        vault_ratio_tolerance: regimen_plan.cropbox_ratio_tolerance,
        vault_ratio_width: regimen_plan.cropbox_ratio_width,
        vault_ratio_height: regimen_plan.cropbox_ratio_height,
    }
}

fn regimen_balance_read(regimen_balance: VaultBalance) -> RegimenBalance {
    RegimenBalance {
        regimen_balance_activity: regimen_balance.vault_balance_activity,
        regimen_balance_method: match regimen_balance.vault_balance_method {
            VaultBalanceMethod::VaultBalanceAverage => RegimenBalanceMethod::RegimenBalanceAverage,
            VaultBalanceMethod::VaultBalanceExtremum => {
                RegimenBalanceMethod::RegimenBalanceExtremum
            }
            VaultBalanceMethod::VaultBalanceMedian => RegimenBalanceMethod::RegimenBalanceMedian,
            VaultBalanceMethod::VaultBalanceManual => RegimenBalanceMethod::RegimenBalanceManual,
        },
        regimen_balance_saturation: regimen_balance.vault_balance_saturation,
        regimen_balance_gain: regimen_balance.vault_balance_gain,
        regimen_balance_sample: regimen_balance.vault_balance_sample,
    }
}

fn regimen_balance_build(regimen_balance: RegimenBalance) -> VaultBalance {
    VaultBalance {
        vault_balance_activity: regimen_balance.regimen_balance_activity,
        vault_balance_method: match regimen_balance.regimen_balance_method {
            RegimenBalanceMethod::RegimenBalanceAverage => VaultBalanceMethod::VaultBalanceAverage,
            RegimenBalanceMethod::RegimenBalanceExtremum => {
                VaultBalanceMethod::VaultBalanceExtremum
            }
            RegimenBalanceMethod::RegimenBalanceMedian => VaultBalanceMethod::VaultBalanceMedian,
            RegimenBalanceMethod::RegimenBalanceManual => VaultBalanceMethod::VaultBalanceManual,
        },
        vault_balance_saturation: regimen_balance.regimen_balance_saturation,
        vault_balance_gain: regimen_balance.regimen_balance_gain,
        vault_balance_sample: regimen_balance.regimen_balance_sample,
    }
}

pub(super) fn regimen_color_read(regimen_color: VaultColor) -> RegimenColor {
    RegimenColor {
        regimen_color_order: regimen_color
            .vault_color_order
            .into_iter()
            .map(|regimen_stage| match regimen_stage {
                VaultColorStage::VaultColorBalance => RegimenStage::RegimenStageBalance,
                VaultColorStage::VaultColorExposure => RegimenStage::RegimenStageExposure,
                VaultColorStage::VaultColorBrightness => RegimenStage::RegimenStageBrightness,
                VaultColorStage::VaultColorContrast => RegimenStage::RegimenStageContrast,
                VaultColorStage::VaultColorGamma => RegimenStage::RegimenStageGamma,
                VaultColorStage::VaultColorSaturation => RegimenStage::RegimenStageSaturation,
                VaultColorStage::VaultColorCurve => RegimenStage::RegimenStageCurve,
            })
            .collect(),
        regimen_color_exposure: RegimenExposure {
            regimen_exposure_activity: regimen_color.vault_color_exposure.vault_exposure_activity,
            regimen_exposure_value: regimen_color.vault_color_exposure.vault_exposure_value,
        },
        regimen_color_brightness: regimen_tone_read(regimen_color.vault_color_brightness),
        regimen_color_contrast: regimen_tone_read(regimen_color.vault_color_contrast),
        regimen_color_gamma: RegimenGamma {
            regimen_gamma_activity: regimen_color.vault_color_gamma.vault_gamma_activity,
            regimen_gamma_master: regimen_color.vault_color_gamma.vault_gamma_master,
            regimen_gamma_red: regimen_color.vault_color_gamma.vault_gamma_red,
            regimen_gamma_green: regimen_color.vault_color_gamma.vault_gamma_green,
            regimen_gamma_blue: regimen_color.vault_color_gamma.vault_gamma_blue,
            regimen_gamma_highlight: regimen_color.vault_color_gamma.vault_gamma_highlight,
        },
        regimen_color_saturation: regimen_tone_read(regimen_color.vault_color_saturation),
        regimen_color_curve: RegimenCurve {
            regimen_curve_activity: regimen_color.vault_color_curve.vault_curve_activity,
            regimen_curve_channel: match regimen_color.vault_color_curve.vault_curve_channel {
                VaultChannel::VaultChannelMaster => RegimenChannel::RegimenChannelMaster,
                VaultChannel::VaultChannelRed => RegimenChannel::RegimenChannelRed,
                VaultChannel::VaultChannelGreen => RegimenChannel::RegimenChannelGreen,
                VaultChannel::VaultChannelBlue => RegimenChannel::RegimenChannelBlue,
            },
            regimen_curve_master: regimen_points_read(
                regimen_color.vault_color_curve.vault_curve_master,
            ),
            regimen_curve_red: regimen_points_read(regimen_color.vault_color_curve.vault_curve_red),
            regimen_curve_green: regimen_points_read(
                regimen_color.vault_color_curve.vault_curve_green,
            ),
            regimen_curve_blue: regimen_points_read(
                regimen_color.vault_color_curve.vault_curve_blue,
            ),
        },
    }
}

fn regimen_color_build(regimen_color: &RegimenColor) -> VaultColor {
    VaultColor {
        vault_color_order: regimen_color
            .regimen_color_order
            .iter()
            .copied()
            .map(|regimen_stage| match regimen_stage {
                RegimenStage::RegimenStageBalance => VaultColorStage::VaultColorBalance,
                RegimenStage::RegimenStageExposure => VaultColorStage::VaultColorExposure,
                RegimenStage::RegimenStageBrightness => VaultColorStage::VaultColorBrightness,
                RegimenStage::RegimenStageContrast => VaultColorStage::VaultColorContrast,
                RegimenStage::RegimenStageGamma => VaultColorStage::VaultColorGamma,
                RegimenStage::RegimenStageSaturation => VaultColorStage::VaultColorSaturation,
                RegimenStage::RegimenStageCurve => VaultColorStage::VaultColorCurve,
            })
            .collect(),
        vault_color_exposure: VaultExposure {
            vault_exposure_activity: regimen_color
                .regimen_color_exposure
                .regimen_exposure_activity,
            vault_exposure_value: regimen_color.regimen_color_exposure.regimen_exposure_value,
        },
        vault_color_brightness: regimen_tone_build(regimen_color.regimen_color_brightness),
        vault_color_contrast: regimen_tone_build(regimen_color.regimen_color_contrast),
        vault_color_gamma: VaultGamma {
            vault_gamma_activity: regimen_color.regimen_color_gamma.regimen_gamma_activity,
            vault_gamma_master: regimen_color.regimen_color_gamma.regimen_gamma_master,
            vault_gamma_red: regimen_color.regimen_color_gamma.regimen_gamma_red,
            vault_gamma_green: regimen_color.regimen_color_gamma.regimen_gamma_green,
            vault_gamma_blue: regimen_color.regimen_color_gamma.regimen_gamma_blue,
            vault_gamma_highlight: regimen_color.regimen_color_gamma.regimen_gamma_highlight,
        },
        vault_color_saturation: regimen_tone_build(regimen_color.regimen_color_saturation),
        vault_color_curve: VaultCurve {
            vault_curve_activity: regimen_color.regimen_color_curve.regimen_curve_activity,
            vault_curve_channel: match regimen_color.regimen_color_curve.regimen_curve_channel {
                RegimenChannel::RegimenChannelMaster => VaultChannel::VaultChannelMaster,
                RegimenChannel::RegimenChannelRed => VaultChannel::VaultChannelRed,
                RegimenChannel::RegimenChannelGreen => VaultChannel::VaultChannelGreen,
                RegimenChannel::RegimenChannelBlue => VaultChannel::VaultChannelBlue,
            },
            vault_curve_master: regimen_points_build(
                &regimen_color.regimen_color_curve.regimen_curve_master,
            ),
            vault_curve_red: regimen_points_build(
                &regimen_color.regimen_color_curve.regimen_curve_red,
            ),
            vault_curve_green: regimen_points_build(
                &regimen_color.regimen_color_curve.regimen_curve_green,
            ),
            vault_curve_blue: regimen_points_build(
                &regimen_color.regimen_color_curve.regimen_curve_blue,
            ),
        },
    }
}

fn regimen_tone_read(regimen_tone: VaultTone) -> RegimenTone {
    RegimenTone {
        regimen_tone_activity: regimen_tone.vault_tone_activity,
        regimen_tone_value: regimen_tone.vault_tone_value,
    }
}

fn regimen_tone_build(regimen_tone: RegimenTone) -> VaultTone {
    VaultTone {
        vault_tone_activity: regimen_tone.regimen_tone_activity,
        vault_tone_value: regimen_tone.regimen_tone_value,
    }
}

fn regimen_points_read(regimen_points: Vec<VaultCurvePoint>) -> Vec<RegimenPoint> {
    regimen_points
        .into_iter()
        .map(|regimen_point| RegimenPoint {
            regimen_point_id: regimen_point.vault_point_id,
            regimen_point_input: regimen_point.vault_point_input,
            regimen_point_output: regimen_point.vault_point_output,
        })
        .collect()
}

fn regimen_points_build(regimen_points: &[RegimenPoint]) -> Vec<VaultCurvePoint> {
    regimen_points
        .iter()
        .copied()
        .map(|regimen_point| VaultCurvePoint {
            vault_point_id: regimen_point.regimen_point_id,
            vault_point_input: regimen_point.regimen_point_input,
            vault_point_output: regimen_point.regimen_point_output,
        })
        .collect()
}
