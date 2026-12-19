use alloc::{string::String, vec::Vec};

use cadroue_workbench::regimen::contract::{
    FramerRotation, RegimenBalance, RegimenBalanceMethod, RegimenChannel, RegimenPoint,
    RegimenRefusal, RegimenSnapshot, RegimenStage, RegimenStanding, RegimenVerdict,
    RegimenVerification,
};
use cadroue_workbench::roundsman::contract::RoundsmanDenial;

use crate::regimen::contract::{RegimenPointSnapshot, RegimenViewSnapshot};

pub(super) struct RegimenViewBuffers {
    pub(super) regimen_order: Vec<u8>,
    pub(super) regimen_master: Vec<RegimenPointSnapshot>,
    pub(super) regimen_red: Vec<RegimenPointSnapshot>,
    pub(super) regimen_green: Vec<RegimenPointSnapshot>,
    pub(super) regimen_blue: Vec<RegimenPointSnapshot>,
}

pub(super) fn regimen_reply_format(
    regimen_result: Result<RegimenVerdict, String>,
) -> (u8, Option<[u8; 16]>, Option<String>) {
    match regimen_result {
        Ok(regimen_verdict) => {
            let regimen_code = match (
                regimen_verdict.regimen_standing_kind,
                regimen_verdict.regimen_refusal_kind,
            ) {
                (_, Some(RegimenRefusal::RegimenRefusalAccess)) => 3,
                (_, Some(RegimenRefusal::RegimenRefusalCapability)) => 4,
                (_, Some(RegimenRefusal::RegimenRefusalSource)) => 5,
                (_, Some(RegimenRefusal::RegimenRefusalInput)) => 6,
                (RegimenStanding::RegimenStandingRevision, None) => 1,
                (RegimenStanding::RegimenStandingParity, None) => 2,
                (RegimenStanding::RegimenStandingPropagation(regimen_message), None) => {
                    return (
                        8,
                        regimen_verdict.regimen_point_marker,
                        Some(regimen_message),
                    );
                }
            };
            (regimen_code, regimen_verdict.regimen_point_marker, None)
        }
        Err(regimen_message) => (7, None, Some(regimen_message)),
    }
}

pub(super) fn regimen_buffers_build(regimen_snapshot: &RegimenSnapshot) -> RegimenViewBuffers {
    let regimen_color = &regimen_snapshot.regimen_color;
    RegimenViewBuffers {
        regimen_order: regimen_color
            .regimen_color_order
            .iter()
            .copied()
            .map(regimen_stage_convert)
            .collect(),
        regimen_master: regimen_points_build(
            &regimen_color.regimen_color_curve.regimen_curve_master,
        ),
        regimen_red: regimen_points_build(&regimen_color.regimen_color_curve.regimen_curve_red),
        regimen_green: regimen_points_build(&regimen_color.regimen_color_curve.regimen_curve_green),
        regimen_blue: regimen_points_build(&regimen_color.regimen_color_curve.regimen_curve_blue),
    }
}

pub(super) fn regimen_view_build(
    regimen_snapshot: &RegimenSnapshot,
    regimen_buffers: &RegimenViewBuffers,
) -> RegimenViewSnapshot {
    let regimen_path = regimen_snapshot.regimen_path.as_deref().unwrap_or("");
    let regimen_plan = &regimen_snapshot.regimen_plan;
    let regimen_balance = &regimen_snapshot.regimen_balance;
    let regimen_color = &regimen_snapshot.regimen_color;
    let regimen_capability = &regimen_snapshot.regimen_capability;
    let (regimen_verification, regimen_denial) = match regimen_capability.regimen_verification {
        RegimenVerification::RegimenVerificationAbsence => (0, 0),
        RegimenVerification::RegimenVerificationProbe => (1, 0),
        RegimenVerification::RegimenVerificationDenial(
            RoundsmanDenial::RoundsmanDenialExhaustion,
        ) => (2, 2),
        RegimenVerification::RegimenVerificationDenial(RoundsmanDenial::RoundsmanDenialWorker) => {
            (2, 3)
        }
        RegimenVerification::RegimenVerificationFailure => (3, 0),
        RegimenVerification::RegimenVerificationSuccess => (4, 0),
    };
    let regimen_color_retention = &regimen_snapshot.regimen_color_retention;
    RegimenViewSnapshot {
        regimen_presence: 1,
        regimen_path_presence: u8::from(regimen_snapshot.regimen_path.is_some()),
        regimen_source_video: u8::from(regimen_snapshot.regimen_source.cropbox_source_video),
        regimen_access_guard: u8::from(regimen_snapshot.regimen_access_guard),
        regimen_omission: u8::from(regimen_snapshot.regimen_omission),
        regimen_crop_rotation: regimen_rotation_convert(regimen_plan.cropbox_rotation),
        regimen_horizontal_flip: u8::from(regimen_plan.cropbox_horizontal_flip),
        regimen_vertical_flip: u8::from(regimen_plan.cropbox_vertical_flip),
        regimen_crop_activation: u8::from(regimen_plan.cropbox_activation),
        regimen_ratio_fixation: u8::from(regimen_plan.cropbox_ratio_fixation),
        regimen_ratio_tolerance: u8::from(regimen_plan.cropbox_ratio_tolerance),
        regimen_balance_activity: u8::from(regimen_balance.regimen_balance_activity),
        regimen_balance_method: regimen_method_convert(regimen_balance.regimen_balance_method),
        regimen_sample_presence: u8::from(regimen_balance.regimen_balance_sample.is_some()),
        regimen_balance_sample: regimen_balance.regimen_balance_sample.unwrap_or([0; 3]),
        regimen_exposure_activity: u8::from(
            regimen_color
                .regimen_color_exposure
                .regimen_exposure_activity,
        ),
        regimen_brightness_activity: u8::from(
            regimen_color.regimen_color_brightness.regimen_tone_activity,
        ),
        regimen_contrast_activity: u8::from(
            regimen_color.regimen_color_contrast.regimen_tone_activity,
        ),
        regimen_gamma_activity: u8::from(regimen_color.regimen_color_gamma.regimen_gamma_activity),
        regimen_saturation_activity: u8::from(
            regimen_color.regimen_color_saturation.regimen_tone_activity,
        ),
        regimen_curve_activity: u8::from(regimen_color.regimen_color_curve.regimen_curve_activity),
        regimen_curve_channel: regimen_channel_convert(
            regimen_color.regimen_color_curve.regimen_curve_channel,
        ),
        regimen_crop_capability: u8::from(regimen_capability.regimen_crop_capability),
        regimen_rotation_capability: u8::from(regimen_capability.regimen_rotation_capability),
        regimen_flip_capability: u8::from(regimen_capability.regimen_flip_capability),
        regimen_balance_capability: u8::from(regimen_capability.regimen_balance_capability),
        regimen_exposure_capability: u8::from(regimen_capability.regimen_exposure_capability),
        regimen_brightness_capability: u8::from(regimen_capability.regimen_brightness_capability),
        regimen_contrast_capability: u8::from(regimen_capability.regimen_contrast_capability),
        regimen_gamma_capability: u8::from(regimen_capability.regimen_gamma_capability),
        regimen_saturation_capability: u8::from(regimen_capability.regimen_saturation_capability),
        regimen_curve_capability: u8::from(regimen_capability.regimen_curve_capability),
        regimen_crop_retention: u8::from(regimen_snapshot.regimen_retention.cropbox_crop_retention),
        regimen_skip_retention: u8::from(regimen_snapshot.regimen_retention.cropbox_skip_retention),
        regimen_balance_retention: u8::from(regimen_snapshot.regimen_balance_retention.is_some()),
        regimen_exposure_retention: u8::from(
            regimen_color_retention.regimen_exposure_retention.is_some(),
        ),
        regimen_brightness_retention: u8::from(
            regimen_color_retention
                .regimen_brightness_retention
                .is_some(),
        ),
        regimen_contrast_retention: u8::from(
            regimen_color_retention.regimen_contrast_retention.is_some(),
        ),
        regimen_gamma_retention: u8::from(
            regimen_color_retention.regimen_gamma_retention.is_some(),
        ),
        regimen_saturation_retention: u8::from(
            regimen_color_retention
                .regimen_saturation_retention
                .is_some(),
        ),
        regimen_curve_retention: u8::from(
            regimen_color_retention.regimen_curve_retention.is_some(),
        ),
        regimen_source_width: regimen_snapshot.regimen_source.cropbox_source_width,
        regimen_source_height: regimen_snapshot.regimen_source.cropbox_source_height,
        regimen_left_edge: regimen_plan.cropbox_left_edge,
        regimen_top_edge: regimen_plan.cropbox_top_edge,
        regimen_right_edge: regimen_plan.cropbox_right_edge,
        regimen_bottom_edge: regimen_plan.cropbox_bottom_edge,
        regimen_ratio_width: regimen_plan.cropbox_ratio_width,
        regimen_ratio_height: regimen_plan.cropbox_ratio_height,
        regimen_balance_saturation: regimen_balance.regimen_balance_saturation,
        regimen_exposure_value: regimen_color.regimen_color_exposure.regimen_exposure_value,
        regimen_brightness_value: regimen_color.regimen_color_brightness.regimen_tone_value,
        regimen_contrast_value: regimen_color.regimen_color_contrast.regimen_tone_value,
        regimen_gamma_master: regimen_color.regimen_color_gamma.regimen_gamma_master,
        regimen_gamma_red: regimen_color.regimen_color_gamma.regimen_gamma_red,
        regimen_gamma_green: regimen_color.regimen_color_gamma.regimen_gamma_green,
        regimen_gamma_blue: regimen_color.regimen_color_gamma.regimen_gamma_blue,
        regimen_gamma_highlight: regimen_color.regimen_color_gamma.regimen_gamma_highlight,
        regimen_saturation_value: regimen_color.regimen_color_saturation.regimen_tone_value,
        regimen_path_bytes: regimen_path.as_ptr(),
        regimen_path_length: regimen_path.len(),
        regimen_color_order: regimen_buffers.regimen_order.as_ptr(),
        regimen_order_length: regimen_buffers.regimen_order.len(),
        regimen_curve_master: regimen_buffers.regimen_master.as_ptr(),
        regimen_master_length: regimen_buffers.regimen_master.len(),
        regimen_curve_red: regimen_buffers.regimen_red.as_ptr(),
        regimen_red_length: regimen_buffers.regimen_red.len(),
        regimen_curve_green: regimen_buffers.regimen_green.as_ptr(),
        regimen_green_length: regimen_buffers.regimen_green.len(),
        regimen_curve_blue: regimen_buffers.regimen_blue.as_ptr(),
        regimen_blue_length: regimen_buffers.regimen_blue.len(),
        regimen_verification,
        regimen_denial,
        regimen_automatic_capability: u8::from(regimen_capability.regimen_automatic_capability),
        regimen_manual_capability: u8::from(regimen_capability.regimen_manual_capability),
        regimen_sample_capability: u8::from(regimen_capability.regimen_sample_capability),
    }
}

pub(super) fn regimen_empty_build() -> RegimenViewSnapshot {
    let regimen_balance = RegimenBalance::default();
    let regimen_empty_points: &[RegimenPointSnapshot] = &[];
    RegimenViewSnapshot {
        regimen_presence: 0,
        regimen_path_presence: 0,
        regimen_source_video: 0,
        regimen_access_guard: 0,
        regimen_omission: 0,
        regimen_crop_rotation: 0,
        regimen_horizontal_flip: 0,
        regimen_vertical_flip: 0,
        regimen_crop_activation: 0,
        regimen_ratio_fixation: 0,
        regimen_ratio_tolerance: 0,
        regimen_balance_activity: u8::from(regimen_balance.regimen_balance_activity),
        regimen_balance_method: regimen_method_convert(regimen_balance.regimen_balance_method),
        regimen_sample_presence: 0,
        regimen_balance_sample: [0; 3],
        regimen_exposure_activity: 0,
        regimen_brightness_activity: 0,
        regimen_contrast_activity: 0,
        regimen_gamma_activity: 0,
        regimen_saturation_activity: 0,
        regimen_curve_activity: 0,
        regimen_curve_channel: 0,
        regimen_crop_capability: 0,
        regimen_rotation_capability: 0,
        regimen_flip_capability: 0,
        regimen_balance_capability: 0,
        regimen_exposure_capability: 0,
        regimen_brightness_capability: 0,
        regimen_contrast_capability: 0,
        regimen_gamma_capability: 0,
        regimen_saturation_capability: 0,
        regimen_curve_capability: 0,
        regimen_crop_retention: 0,
        regimen_skip_retention: 0,
        regimen_balance_retention: 0,
        regimen_exposure_retention: 0,
        regimen_brightness_retention: 0,
        regimen_contrast_retention: 0,
        regimen_gamma_retention: 0,
        regimen_saturation_retention: 0,
        regimen_curve_retention: 0,
        regimen_source_width: 0,
        regimen_source_height: 0,
        regimen_left_edge: 0,
        regimen_top_edge: 0,
        regimen_right_edge: 0,
        regimen_bottom_edge: 0,
        regimen_ratio_width: 0,
        regimen_ratio_height: 0,
        regimen_balance_saturation: regimen_balance.regimen_balance_saturation,
        regimen_exposure_value: 0.0,
        regimen_brightness_value: 0.0,
        regimen_contrast_value: 0.0,
        regimen_gamma_master: 0.0,
        regimen_gamma_red: 0.0,
        regimen_gamma_green: 0.0,
        regimen_gamma_blue: 0.0,
        regimen_gamma_highlight: 0.0,
        regimen_saturation_value: 0.0,
        regimen_path_bytes: "".as_ptr(),
        regimen_path_length: 0,
        regimen_color_order: "".as_ptr(),
        regimen_order_length: 0,
        regimen_curve_master: regimen_empty_points.as_ptr(),
        regimen_master_length: 0,
        regimen_curve_red: regimen_empty_points.as_ptr(),
        regimen_red_length: 0,
        regimen_curve_green: regimen_empty_points.as_ptr(),
        regimen_green_length: 0,
        regimen_curve_blue: regimen_empty_points.as_ptr(),
        regimen_blue_length: 0,
        regimen_verification: 0,
        regimen_denial: 0,
        regimen_automatic_capability: 0,
        regimen_manual_capability: 0,
        regimen_sample_capability: 0,
    }
}

fn regimen_points_build(regimen_points: &[RegimenPoint]) -> Vec<RegimenPointSnapshot> {
    regimen_points
        .iter()
        .copied()
        .map(|regimen_point| RegimenPointSnapshot {
            regimen_point_id: regimen_point.regimen_point_id,
            regimen_point_input: regimen_point.regimen_point_input,
            regimen_point_output: regimen_point.regimen_point_output,
        })
        .collect()
}

fn regimen_rotation_convert(regimen_rotation: FramerRotation) -> u8 {
    match regimen_rotation {
        FramerRotation::FramerRotationAbsence => 0,
        FramerRotation::FramerClockwiseRotation => 1,
        FramerRotation::FramerRotationHalf => 2,
        FramerRotation::FramerCounterclockwiseRotation => 3,
    }
}

fn regimen_method_convert(regimen_method: RegimenBalanceMethod) -> u8 {
    match regimen_method {
        RegimenBalanceMethod::RegimenBalanceAverage => 0,
        RegimenBalanceMethod::RegimenBalanceExtremum => 1,
        RegimenBalanceMethod::RegimenBalanceMedian => 2,
        RegimenBalanceMethod::RegimenBalanceManual => 3,
    }
}

fn regimen_channel_convert(regimen_channel: RegimenChannel) -> u8 {
    match regimen_channel {
        RegimenChannel::RegimenChannelMaster => 0,
        RegimenChannel::RegimenChannelRed => 1,
        RegimenChannel::RegimenChannelGreen => 2,
        RegimenChannel::RegimenChannelBlue => 3,
    }
}

fn regimen_stage_convert(regimen_stage: RegimenStage) -> u8 {
    match regimen_stage {
        RegimenStage::RegimenStageBalance => 0,
        RegimenStage::RegimenStageExposure => 1,
        RegimenStage::RegimenStageBrightness => 2,
        RegimenStage::RegimenStageContrast => 3,
        RegimenStage::RegimenStageGamma => 4,
        RegimenStage::RegimenStageSaturation => 5,
        RegimenStage::RegimenStageCurve => 6,
    }
}
