use alloc::{string::String, vec::Vec};

use cadroue_domain::vault::contract::{
    VaultBalance, VaultBalanceMethod, VaultChannel, VaultColor, VaultColorStage, VaultCropPlan,
    VaultCurve, VaultCurvePoint, VaultEditEntry, VaultExposure, VaultFailure, VaultGamma,
    VaultRotation, VaultTone,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct VaultCropData {
    vault_left_edge: u32,
    vault_top_edge: u32,
    vault_right_edge: u32,
    vault_bottom_edge: u32,
    vault_crop_rotation: u8,
    vault_horizontal_flip: bool,
    vault_vertical_flip: bool,
    vault_crop_activation: bool,
    vault_ratio_fixation: bool,
    vault_ratio_tolerance: bool,
    vault_ratio_width: u32,
    vault_ratio_height: u32,
}

#[derive(Serialize, Deserialize)]
struct VaultBalanceData {
    vault_balance_activity: bool,
    vault_balance_method: u8,
    vault_balance_saturation: u64,
    vault_balance_gain: [u64; 3],
    vault_balance_sample: Option<[u8; 3]>,
}

#[derive(Serialize, Deserialize)]
struct VaultPointData {
    vault_point_id: [u8; 16],
    vault_point_input: u64,
    vault_point_output: u64,
}

#[derive(Serialize, Deserialize)]
struct VaultCurveData {
    vault_curve_activity: bool,
    vault_curve_channel: u8,
    vault_curve_master: Vec<VaultPointData>,
    vault_curve_red: Vec<VaultPointData>,
    vault_curve_green: Vec<VaultPointData>,
    vault_curve_blue: Vec<VaultPointData>,
}

#[derive(Serialize, Deserialize)]
struct VaultColorData {
    vault_color_order: Vec<u8>,
    vault_color_exposure: (bool, u64),
    vault_color_brightness: (bool, u64),
    vault_color_contrast: (bool, u64),
    vault_color_gamma: (bool, [u64; 5]),
    vault_color_saturation: (bool, u64),
    vault_color_curve: VaultCurveData,
}

#[derive(Serialize, Deserialize)]
struct VaultEditData {
    vault_edit_tag: String,
    vault_edit_revision: u32,
    vault_edit_crop: Option<VaultCropData>,
    vault_edit_omission: Option<bool>,
    vault_edit_balance: Option<VaultBalanceData>,
    vault_edit_color: Option<VaultColorData>,
    vault_edit_duration: Option<[u64; 2]>,
}

pub(super) fn vault_edit_format(vault_entry: &VaultEditEntry) -> Result<String, VaultFailure> {
    let vault_data = VaultEditData {
        vault_edit_tag: String::from("Cadroue.Vault.Edit"),
        vault_edit_revision: 1,
        vault_edit_crop: vault_entry.vault_edit_crop.map(vault_crop_format),
        vault_edit_omission: vault_entry.vault_edit_omission,
        vault_edit_balance: vault_entry.vault_edit_balance.map(vault_balance_format),
        vault_edit_color: vault_entry
            .vault_edit_color
            .as_ref()
            .map(vault_color_format),
        vault_edit_duration: vault_entry
            .vault_edit_duration
            .map(|vault_value| [(vault_value >> 64) as u64, vault_value as u64]),
    };
    serde_json::to_string(&vault_data).map_err(|_| VaultFailure::VaultInvalidFailure)
}

pub(super) fn vault_edit_parse(vault_bytes: &[u8]) -> Result<VaultEditEntry, VaultFailure> {
    let vault_data: VaultEditData =
        serde_json::from_slice(vault_bytes).map_err(|_| VaultFailure::VaultCorruptFailure)?;
    if vault_data.vault_edit_tag != "Cadroue.Vault.Edit" || vault_data.vault_edit_revision != 1 {
        return Err(VaultFailure::VaultCorruptFailure);
    }
    Ok(VaultEditEntry {
        vault_edit_crop: vault_data
            .vault_edit_crop
            .map(vault_crop_parse)
            .transpose()?,
        vault_edit_omission: vault_data.vault_edit_omission,
        vault_edit_balance: vault_data
            .vault_edit_balance
            .map(vault_balance_parse)
            .transpose()?,
        vault_edit_color: vault_data
            .vault_edit_color
            .map(vault_color_parse)
            .transpose()?,
        vault_edit_duration: vault_data
            .vault_edit_duration
            .map(|[vault_head, vault_tail]| {
                (u128::from(vault_head) << 64) | u128::from(vault_tail)
            }),
    })
}

fn vault_crop_format(vault_crop: VaultCropPlan) -> VaultCropData {
    VaultCropData {
        vault_left_edge: vault_crop.vault_left_edge,
        vault_top_edge: vault_crop.vault_top_edge,
        vault_right_edge: vault_crop.vault_right_edge,
        vault_bottom_edge: vault_crop.vault_bottom_edge,
        vault_crop_rotation: match vault_crop.vault_crop_rotation {
            VaultRotation::VaultRotationAbsence => 0,
            VaultRotation::VaultClockwiseRotation => 1,
            VaultRotation::VaultRotationHalf => 2,
            VaultRotation::VaultCounterclockwiseRotation => 3,
        },
        vault_horizontal_flip: vault_crop.vault_horizontal_flip,
        vault_vertical_flip: vault_crop.vault_vertical_flip,
        vault_crop_activation: vault_crop.vault_crop_activation,
        vault_ratio_fixation: vault_crop.vault_ratio_fixation,
        vault_ratio_tolerance: vault_crop.vault_ratio_tolerance,
        vault_ratio_width: vault_crop.vault_ratio_width,
        vault_ratio_height: vault_crop.vault_ratio_height,
    }
}

fn vault_crop_parse(vault_data: VaultCropData) -> Result<VaultCropPlan, VaultFailure> {
    let vault_rotation = match vault_data.vault_crop_rotation {
        0 => VaultRotation::VaultRotationAbsence,
        1 => VaultRotation::VaultClockwiseRotation,
        2 => VaultRotation::VaultRotationHalf,
        3 => VaultRotation::VaultCounterclockwiseRotation,
        _ => return Err(VaultFailure::VaultCorruptFailure),
    };
    Ok(VaultCropPlan {
        vault_left_edge: vault_data.vault_left_edge,
        vault_top_edge: vault_data.vault_top_edge,
        vault_right_edge: vault_data.vault_right_edge,
        vault_bottom_edge: vault_data.vault_bottom_edge,
        vault_crop_rotation: vault_rotation,
        vault_horizontal_flip: vault_data.vault_horizontal_flip,
        vault_vertical_flip: vault_data.vault_vertical_flip,
        vault_crop_activation: vault_data.vault_crop_activation,
        vault_ratio_fixation: vault_data.vault_ratio_fixation,
        vault_ratio_tolerance: vault_data.vault_ratio_tolerance,
        vault_ratio_width: vault_data.vault_ratio_width,
        vault_ratio_height: vault_data.vault_ratio_height,
    })
}

fn vault_balance_format(vault_balance: VaultBalance) -> VaultBalanceData {
    VaultBalanceData {
        vault_balance_activity: vault_balance.vault_balance_activity,
        vault_balance_method: match vault_balance.vault_balance_method {
            VaultBalanceMethod::VaultBalanceAverage => 0,
            VaultBalanceMethod::VaultBalanceExtremum => 1,
            VaultBalanceMethod::VaultBalanceMedian => 2,
            VaultBalanceMethod::VaultBalanceManual => 3,
        },
        vault_balance_saturation: vault_balance.vault_balance_saturation.to_bits(),
        vault_balance_gain: vault_balance.vault_balance_gain.map(f64::to_bits),
        vault_balance_sample: vault_balance.vault_balance_sample,
    }
}

fn vault_balance_parse(vault_data: VaultBalanceData) -> Result<VaultBalance, VaultFailure> {
    let vault_method = match vault_data.vault_balance_method {
        0 => VaultBalanceMethod::VaultBalanceAverage,
        1 => VaultBalanceMethod::VaultBalanceExtremum,
        2 => VaultBalanceMethod::VaultBalanceMedian,
        3 => VaultBalanceMethod::VaultBalanceManual,
        _ => return Err(VaultFailure::VaultCorruptFailure),
    };
    Ok(VaultBalance {
        vault_balance_activity: vault_data.vault_balance_activity,
        vault_balance_method: vault_method,
        vault_balance_saturation: f64::from_bits(vault_data.vault_balance_saturation),
        vault_balance_gain: vault_data.vault_balance_gain.map(f64::from_bits),
        vault_balance_sample: vault_data.vault_balance_sample,
    })
}

fn vault_color_format(vault_color: &VaultColor) -> VaultColorData {
    VaultColorData {
        vault_color_order: vault_color
            .vault_color_order
            .iter()
            .map(|vault_stage| match vault_stage {
                VaultColorStage::VaultColorBalance => 0,
                VaultColorStage::VaultColorExposure => 1,
                VaultColorStage::VaultColorBrightness => 2,
                VaultColorStage::VaultColorContrast => 3,
                VaultColorStage::VaultColorGamma => 4,
                VaultColorStage::VaultColorSaturation => 5,
                VaultColorStage::VaultColorCurve => 6,
            })
            .collect(),
        vault_color_exposure: (
            vault_color.vault_color_exposure.vault_exposure_activity,
            vault_color
                .vault_color_exposure
                .vault_exposure_value
                .to_bits(),
        ),
        vault_color_brightness: vault_tone_format(vault_color.vault_color_brightness),
        vault_color_contrast: vault_tone_format(vault_color.vault_color_contrast),
        vault_color_gamma: (
            vault_color.vault_color_gamma.vault_gamma_activity,
            [
                vault_color.vault_color_gamma.vault_gamma_master.to_bits(),
                vault_color.vault_color_gamma.vault_gamma_red.to_bits(),
                vault_color.vault_color_gamma.vault_gamma_green.to_bits(),
                vault_color.vault_color_gamma.vault_gamma_blue.to_bits(),
                vault_color
                    .vault_color_gamma
                    .vault_gamma_highlight
                    .to_bits(),
            ],
        ),
        vault_color_saturation: vault_tone_format(vault_color.vault_color_saturation),
        vault_color_curve: vault_curve_format(&vault_color.vault_color_curve),
    }
}

fn vault_color_parse(vault_data: VaultColorData) -> Result<VaultColor, VaultFailure> {
    let vault_order = vault_data
        .vault_color_order
        .into_iter()
        .map(|vault_code| match vault_code {
            0 => Ok(VaultColorStage::VaultColorBalance),
            1 => Ok(VaultColorStage::VaultColorExposure),
            2 => Ok(VaultColorStage::VaultColorBrightness),
            3 => Ok(VaultColorStage::VaultColorContrast),
            4 => Ok(VaultColorStage::VaultColorGamma),
            5 => Ok(VaultColorStage::VaultColorSaturation),
            6 => Ok(VaultColorStage::VaultColorCurve),
            _ => Err(VaultFailure::VaultCorruptFailure),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(VaultColor {
        vault_color_order: vault_order,
        vault_color_exposure: VaultExposure {
            vault_exposure_activity: vault_data.vault_color_exposure.0,
            vault_exposure_value: f64::from_bits(vault_data.vault_color_exposure.1),
        },
        vault_color_brightness: vault_tone_parse(vault_data.vault_color_brightness),
        vault_color_contrast: vault_tone_parse(vault_data.vault_color_contrast),
        vault_color_gamma: {
            let [
                vault_master,
                vault_red,
                vault_green,
                vault_blue,
                vault_highlight,
            ] = vault_data.vault_color_gamma.1.map(f64::from_bits);
            VaultGamma {
                vault_gamma_activity: vault_data.vault_color_gamma.0,
                vault_gamma_master: vault_master,
                vault_gamma_red: vault_red,
                vault_gamma_green: vault_green,
                vault_gamma_blue: vault_blue,
                vault_gamma_highlight: vault_highlight,
            }
        },
        vault_color_saturation: vault_tone_parse(vault_data.vault_color_saturation),
        vault_color_curve: vault_curve_parse(vault_data.vault_color_curve)?,
    })
}

fn vault_tone_format(vault_tone: VaultTone) -> (bool, u64) {
    (
        vault_tone.vault_tone_activity,
        vault_tone.vault_tone_value.to_bits(),
    )
}

fn vault_tone_parse((vault_tone_activity, vault_tone_value): (bool, u64)) -> VaultTone {
    VaultTone {
        vault_tone_activity,
        vault_tone_value: f64::from_bits(vault_tone_value),
    }
}

fn vault_curve_format(vault_curve: &VaultCurve) -> VaultCurveData {
    VaultCurveData {
        vault_curve_activity: vault_curve.vault_curve_activity,
        vault_curve_channel: match vault_curve.vault_curve_channel {
            VaultChannel::VaultChannelMaster => 0,
            VaultChannel::VaultChannelRed => 1,
            VaultChannel::VaultChannelGreen => 2,
            VaultChannel::VaultChannelBlue => 3,
        },
        vault_curve_master: vault_points_format(&vault_curve.vault_curve_master),
        vault_curve_red: vault_points_format(&vault_curve.vault_curve_red),
        vault_curve_green: vault_points_format(&vault_curve.vault_curve_green),
        vault_curve_blue: vault_points_format(&vault_curve.vault_curve_blue),
    }
}

fn vault_curve_parse(vault_data: VaultCurveData) -> Result<VaultCurve, VaultFailure> {
    let vault_channel = match vault_data.vault_curve_channel {
        0 => VaultChannel::VaultChannelMaster,
        1 => VaultChannel::VaultChannelRed,
        2 => VaultChannel::VaultChannelGreen,
        3 => VaultChannel::VaultChannelBlue,
        _ => return Err(VaultFailure::VaultCorruptFailure),
    };
    Ok(VaultCurve {
        vault_curve_activity: vault_data.vault_curve_activity,
        vault_curve_channel: vault_channel,
        vault_curve_master: vault_points_parse(vault_data.vault_curve_master),
        vault_curve_red: vault_points_parse(vault_data.vault_curve_red),
        vault_curve_green: vault_points_parse(vault_data.vault_curve_green),
        vault_curve_blue: vault_points_parse(vault_data.vault_curve_blue),
    })
}

fn vault_points_format(vault_points: &[VaultCurvePoint]) -> Vec<VaultPointData> {
    vault_points
        .iter()
        .map(|vault_point| VaultPointData {
            vault_point_id: vault_point.vault_point_id,
            vault_point_input: vault_point.vault_point_input.to_bits(),
            vault_point_output: vault_point.vault_point_output.to_bits(),
        })
        .collect()
}

fn vault_points_parse(vault_points: Vec<VaultPointData>) -> Vec<VaultCurvePoint> {
    vault_points
        .into_iter()
        .map(|vault_point| VaultCurvePoint {
            vault_point_id: vault_point.vault_point_id,
            vault_point_input: f64::from_bits(vault_point.vault_point_input),
            vault_point_output: f64::from_bits(vault_point.vault_point_output),
        })
        .collect()
}
