mod stage;

use alloc::vec::Vec;
use cadroue_application::diorama::contract;
use cadroue_application::vault::contract::{
    VaultBalance, VaultBalanceMethod, VaultChannel, VaultCropPlan, VaultCurve, VaultCurvePoint,
    VaultExposure, VaultGamma, VaultRotation, VaultTone,
};

use crate::diorama::contract::DioramaInspector;
use crate::regimen::contract::{
    CropboxPlan, CropboxRetention, FramerRotation, RegimenBalance, RegimenBalanceMethod,
    RegimenChannel, RegimenColorRetention, RegimenCurve, RegimenExposure, RegimenGamma,
    RegimenPoint, RegimenRetention, RegimenTone,
};

pub(super) fn diorama_inspector_convert(
    diorama_unit_inspector: contract::DioramaInspector,
) -> DioramaInspector {
    DioramaInspector {
        diorama_inspector_edit: diorama_unit_inspector
            .diorama_inspector_edit
            .map(diorama_edit_convert),
        diorama_inspector_color: diorama_unit_inspector
            .diorama_inspector_color
            .map(diorama_color_convert),
        diorama_inspector_fix: diorama_unit_inspector
            .diorama_inspector_fix
            .map(stage::diorama_fix_convert),
        diorama_inspector_audio: diorama_unit_inspector
            .diorama_inspector_audio
            .map(stage::diorama_audio_convert),
        diorama_inspector_detector: diorama_unit_inspector
            .diorama_inspector_detector
            .map(stage::diorama_detector_convert),
        diorama_inspector_group: diorama_unit_inspector
            .diorama_inspector_group
            .map(stage::diorama_group_convert),
    }
}

pub(super) fn diorama_inspector_build(
    diorama_inspector: &DioramaInspector,
) -> contract::DioramaInspector {
    contract::DioramaInspector {
        diorama_inspector_edit: diorama_inspector
            .diorama_inspector_edit
            .as_ref()
            .map(diorama_edit_build),
        diorama_inspector_color: diorama_inspector
            .diorama_inspector_color
            .as_ref()
            .map(diorama_color_build),
        diorama_inspector_fix: diorama_inspector
            .diorama_inspector_fix
            .as_ref()
            .map(stage::diorama_fix_build),
        diorama_inspector_audio: diorama_inspector
            .diorama_inspector_audio
            .as_ref()
            .map(stage::diorama_audio_build),
        diorama_inspector_detector: diorama_inspector
            .diorama_inspector_detector
            .as_ref()
            .map(stage::diorama_detector_build),
        diorama_inspector_group: diorama_inspector
            .diorama_inspector_group
            .map(stage::diorama_group_build),
    }
}

fn diorama_edit_convert(diorama_unit_edit: contract::DioramaEditRetention) -> RegimenRetention {
    let diorama_crop = diorama_unit_edit.diorama_edit_plan;
    (
        CropboxPlan {
            cropbox_left_edge: diorama_crop.vault_left_edge,
            cropbox_top_edge: diorama_crop.vault_top_edge,
            cropbox_right_edge: diorama_crop.vault_right_edge,
            cropbox_bottom_edge: diorama_crop.vault_bottom_edge,
            cropbox_rotation: match diorama_crop.vault_crop_rotation {
                VaultRotation::VaultRotationAbsence => FramerRotation::FramerRotationAbsence,
                VaultRotation::VaultClockwiseRotation => FramerRotation::FramerClockwiseRotation,
                VaultRotation::VaultRotationHalf => FramerRotation::FramerRotationHalf,
                VaultRotation::VaultCounterclockwiseRotation => {
                    FramerRotation::FramerCounterclockwiseRotation
                }
            },
            cropbox_horizontal_flip: diorama_crop.vault_horizontal_flip,
            cropbox_vertical_flip: diorama_crop.vault_vertical_flip,
            cropbox_activation: diorama_crop.vault_crop_activation,
            cropbox_ratio_fixation: diorama_crop.vault_ratio_fixation,
            cropbox_ratio_tolerance: diorama_crop.vault_ratio_tolerance,
            cropbox_ratio_width: diorama_crop.vault_ratio_width,
            cropbox_ratio_height: diorama_crop.vault_ratio_height,
        },
        CropboxRetention {
            cropbox_crop_retention: diorama_unit_edit
                .diorama_edit_retention
                .diorama_crop_retention,
            cropbox_skip_retention: diorama_unit_edit
                .diorama_edit_retention
                .diorama_skip_retention,
        },
        diorama_unit_edit
            .diorama_edit_balance
            .map(|diorama_balance| RegimenBalance {
                regimen_balance_activity: diorama_balance.vault_balance_activity,
                regimen_balance_method: match diorama_balance.vault_balance_method {
                    VaultBalanceMethod::VaultBalanceAverage => {
                        RegimenBalanceMethod::RegimenBalanceAverage
                    }
                    VaultBalanceMethod::VaultBalanceExtremum => {
                        RegimenBalanceMethod::RegimenBalanceExtremum
                    }
                    VaultBalanceMethod::VaultBalanceMedian => {
                        RegimenBalanceMethod::RegimenBalanceMedian
                    }
                    VaultBalanceMethod::VaultBalanceManual => {
                        RegimenBalanceMethod::RegimenBalanceManual
                    }
                },
                regimen_balance_saturation: diorama_balance.vault_balance_saturation,
                regimen_balance_gain: diorama_balance.vault_balance_gain,
                regimen_balance_sample: diorama_balance.vault_balance_sample,
            }),
    )
}

fn diorama_edit_build(diorama_edit: &RegimenRetention) -> contract::DioramaEditRetention {
    let diorama_crop = diorama_edit.0;
    contract::DioramaEditRetention {
        diorama_edit_plan: VaultCropPlan {
            vault_left_edge: diorama_crop.cropbox_left_edge,
            vault_top_edge: diorama_crop.cropbox_top_edge,
            vault_right_edge: diorama_crop.cropbox_right_edge,
            vault_bottom_edge: diorama_crop.cropbox_bottom_edge,
            vault_crop_rotation: match diorama_crop.cropbox_rotation {
                FramerRotation::FramerRotationAbsence => VaultRotation::VaultRotationAbsence,
                FramerRotation::FramerClockwiseRotation => VaultRotation::VaultClockwiseRotation,
                FramerRotation::FramerRotationHalf => VaultRotation::VaultRotationHalf,
                FramerRotation::FramerCounterclockwiseRotation => {
                    VaultRotation::VaultCounterclockwiseRotation
                }
            },
            vault_horizontal_flip: diorama_crop.cropbox_horizontal_flip,
            vault_vertical_flip: diorama_crop.cropbox_vertical_flip,
            vault_crop_activation: diorama_crop.cropbox_activation,
            vault_ratio_fixation: diorama_crop.cropbox_ratio_fixation,
            vault_ratio_tolerance: diorama_crop.cropbox_ratio_tolerance,
            vault_ratio_width: diorama_crop.cropbox_ratio_width,
            vault_ratio_height: diorama_crop.cropbox_ratio_height,
        },
        diorama_edit_retention: contract::DioramaCropRetention {
            diorama_crop_retention: diorama_edit.1.cropbox_crop_retention,
            diorama_skip_retention: diorama_edit.1.cropbox_skip_retention,
        },
        diorama_edit_balance: diorama_edit.2.map(|diorama_balance| VaultBalance {
            vault_balance_activity: diorama_balance.regimen_balance_activity,
            vault_balance_method: match diorama_balance.regimen_balance_method {
                RegimenBalanceMethod::RegimenBalanceAverage => {
                    VaultBalanceMethod::VaultBalanceAverage
                }
                RegimenBalanceMethod::RegimenBalanceExtremum => {
                    VaultBalanceMethod::VaultBalanceExtremum
                }
                RegimenBalanceMethod::RegimenBalanceMedian => {
                    VaultBalanceMethod::VaultBalanceMedian
                }
                RegimenBalanceMethod::RegimenBalanceManual => {
                    VaultBalanceMethod::VaultBalanceManual
                }
            },
            vault_balance_saturation: diorama_balance.regimen_balance_saturation,
            vault_balance_gain: diorama_balance.regimen_balance_gain,
            vault_balance_sample: diorama_balance.regimen_balance_sample,
        }),
    }
}

fn diorama_color_convert(
    diorama_unit_color: contract::DioramaColorRetention,
) -> RegimenColorRetention {
    let diorama_tone_convert = |diorama_item: VaultTone| RegimenTone {
        regimen_tone_activity: diorama_item.vault_tone_activity,
        regimen_tone_value: diorama_item.vault_tone_value,
    };
    RegimenColorRetention {
        regimen_exposure_retention: diorama_unit_color.diorama_exposure_retention.map(
            |diorama_item| RegimenExposure {
                regimen_exposure_activity: diorama_item.vault_exposure_activity,
                regimen_exposure_value: diorama_item.vault_exposure_value,
            },
        ),
        regimen_brightness_retention: diorama_unit_color
            .diorama_brightness_retention
            .map(diorama_tone_convert),
        regimen_contrast_retention: diorama_unit_color
            .diorama_contrast_retention
            .map(diorama_tone_convert),
        regimen_gamma_retention: diorama_unit_color
            .diorama_gamma_retention
            .map(|diorama_item| RegimenGamma {
                regimen_gamma_activity: diorama_item.vault_gamma_activity,
                regimen_gamma_master: diorama_item.vault_gamma_master,
                regimen_gamma_red: diorama_item.vault_gamma_red,
                regimen_gamma_green: diorama_item.vault_gamma_green,
                regimen_gamma_blue: diorama_item.vault_gamma_blue,
                regimen_gamma_highlight: diorama_item.vault_gamma_highlight,
            }),
        regimen_saturation_retention: diorama_unit_color
            .diorama_saturation_retention
            .map(diorama_tone_convert),
        regimen_curve_retention: diorama_unit_color
            .diorama_curve_retention
            .map(diorama_curve_convert),
    }
}

fn diorama_color_build(diorama_color: &RegimenColorRetention) -> contract::DioramaColorRetention {
    let diorama_tone_build = |diorama_item: RegimenTone| VaultTone {
        vault_tone_activity: diorama_item.regimen_tone_activity,
        vault_tone_value: diorama_item.regimen_tone_value,
    };
    contract::DioramaColorRetention {
        diorama_exposure_retention: diorama_color
            .regimen_exposure_retention
            .map(|diorama_item| VaultExposure {
                vault_exposure_activity: diorama_item.regimen_exposure_activity,
                vault_exposure_value: diorama_item.regimen_exposure_value,
            }),
        diorama_brightness_retention: diorama_color
            .regimen_brightness_retention
            .map(diorama_tone_build),
        diorama_contrast_retention: diorama_color
            .regimen_contrast_retention
            .map(diorama_tone_build),
        diorama_gamma_retention: diorama_color.regimen_gamma_retention.map(|diorama_item| {
            VaultGamma {
                vault_gamma_activity: diorama_item.regimen_gamma_activity,
                vault_gamma_master: diorama_item.regimen_gamma_master,
                vault_gamma_red: diorama_item.regimen_gamma_red,
                vault_gamma_green: diorama_item.regimen_gamma_green,
                vault_gamma_blue: diorama_item.regimen_gamma_blue,
                vault_gamma_highlight: diorama_item.regimen_gamma_highlight,
            }
        }),
        diorama_saturation_retention: diorama_color
            .regimen_saturation_retention
            .map(diorama_tone_build),
        diorama_curve_retention: diorama_color
            .regimen_curve_retention
            .as_ref()
            .map(diorama_curve_build),
    }
}

fn diorama_curve_convert(diorama_curve: VaultCurve) -> RegimenCurve {
    RegimenCurve {
        regimen_curve_activity: diorama_curve.vault_curve_activity,
        regimen_curve_channel: match diorama_curve.vault_curve_channel {
            VaultChannel::VaultChannelMaster => RegimenChannel::RegimenChannelMaster,
            VaultChannel::VaultChannelRed => RegimenChannel::RegimenChannelRed,
            VaultChannel::VaultChannelGreen => RegimenChannel::RegimenChannelGreen,
            VaultChannel::VaultChannelBlue => RegimenChannel::RegimenChannelBlue,
        },
        regimen_curve_master: diorama_points_convert(diorama_curve.vault_curve_master),
        regimen_curve_red: diorama_points_convert(diorama_curve.vault_curve_red),
        regimen_curve_green: diorama_points_convert(diorama_curve.vault_curve_green),
        regimen_curve_blue: diorama_points_convert(diorama_curve.vault_curve_blue),
    }
}

fn diorama_curve_build(diorama_curve: &RegimenCurve) -> VaultCurve {
    VaultCurve {
        vault_curve_activity: diorama_curve.regimen_curve_activity,
        vault_curve_channel: match diorama_curve.regimen_curve_channel {
            RegimenChannel::RegimenChannelMaster => VaultChannel::VaultChannelMaster,
            RegimenChannel::RegimenChannelRed => VaultChannel::VaultChannelRed,
            RegimenChannel::RegimenChannelGreen => VaultChannel::VaultChannelGreen,
            RegimenChannel::RegimenChannelBlue => VaultChannel::VaultChannelBlue,
        },
        vault_curve_master: diorama_points_build(&diorama_curve.regimen_curve_master),
        vault_curve_red: diorama_points_build(&diorama_curve.regimen_curve_red),
        vault_curve_green: diorama_points_build(&diorama_curve.regimen_curve_green),
        vault_curve_blue: diorama_points_build(&diorama_curve.regimen_curve_blue),
    }
}

fn diorama_points_convert(diorama_points: Vec<VaultCurvePoint>) -> Vec<RegimenPoint> {
    diorama_points
        .into_iter()
        .map(|diorama_item| RegimenPoint {
            regimen_point_id: diorama_item.vault_point_id,
            regimen_point_input: diorama_item.vault_point_input,
            regimen_point_output: diorama_item.vault_point_output,
        })
        .collect()
}

fn diorama_points_build(diorama_points: &[RegimenPoint]) -> Vec<VaultCurvePoint> {
    diorama_points
        .iter()
        .map(|diorama_item| VaultCurvePoint {
            vault_point_id: diorama_item.regimen_point_id,
            vault_point_input: diorama_item.regimen_point_input,
            vault_point_output: diorama_item.regimen_point_output,
        })
        .collect()
}
