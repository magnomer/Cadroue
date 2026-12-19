use alloc::vec::Vec;

use cadroue_domain::diorama::contract::{DioramaColorRetention, DioramaStoreRefusal};
use cadroue_domain::vault::contract::{
    VaultChannel, VaultCurve, VaultCurvePoint, VaultExposure, VaultGamma, VaultTone,
};
use serde::{Deserialize, Serialize};

use super::codec::diorama_code_build;

diorama_code_build!(diorama_channel_format, diorama_channel_parse, VaultChannel, [
    VaultChannelMaster => 0,
    VaultChannelRed => 1,
    VaultChannelGreen => 2,
    VaultChannelBlue => 3,
]);

#[derive(Serialize, Deserialize)]
struct DioramaPointData {
    diorama_point_id: [u8; 16],
    diorama_point_input: u64,
    diorama_point_output: u64,
}

#[derive(Serialize, Deserialize)]
struct DioramaCurveData {
    diorama_curve_activity: bool,
    diorama_curve_channel: u8,
    diorama_curve_master: Vec<DioramaPointData>,
    diorama_curve_red: Vec<DioramaPointData>,
    diorama_curve_green: Vec<DioramaPointData>,
    diorama_curve_blue: Vec<DioramaPointData>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct DioramaColorData {
    diorama_exposure_retention: Option<(bool, u64)>,
    diorama_brightness_retention: Option<(bool, u64)>,
    diorama_contrast_retention: Option<(bool, u64)>,
    diorama_gamma_retention: Option<(bool, [u64; 5])>,
    diorama_saturation_retention: Option<(bool, u64)>,
    diorama_curve_retention: Option<DioramaCurveData>,
}

fn diorama_tone_format(diorama_item: VaultTone) -> (bool, u64) {
    (
        diorama_item.vault_tone_activity,
        diorama_item.vault_tone_value.to_bits(),
    )
}

fn diorama_tone_parse((diorama_activity, diorama_value): (bool, u64)) -> VaultTone {
    VaultTone {
        vault_tone_activity: diorama_activity,
        vault_tone_value: f64::from_bits(diorama_value),
    }
}

pub(super) fn diorama_color_format(diorama_color: &DioramaColorRetention) -> DioramaColorData {
    DioramaColorData {
        diorama_exposure_retention: diorama_color
            .diorama_exposure_retention
            .map(|diorama_item| {
                (
                    diorama_item.vault_exposure_activity,
                    diorama_item.vault_exposure_value.to_bits(),
                )
            }),
        diorama_brightness_retention: diorama_color
            .diorama_brightness_retention
            .map(diorama_tone_format),
        diorama_contrast_retention: diorama_color
            .diorama_contrast_retention
            .map(diorama_tone_format),
        diorama_gamma_retention: diorama_color.diorama_gamma_retention.map(|diorama_item| {
            (
                diorama_item.vault_gamma_activity,
                [
                    diorama_item.vault_gamma_master.to_bits(),
                    diorama_item.vault_gamma_red.to_bits(),
                    diorama_item.vault_gamma_green.to_bits(),
                    diorama_item.vault_gamma_blue.to_bits(),
                    diorama_item.vault_gamma_highlight.to_bits(),
                ],
            )
        }),
        diorama_saturation_retention: diorama_color
            .diorama_saturation_retention
            .map(diorama_tone_format),
        diorama_curve_retention: diorama_color.diorama_curve_retention.as_ref().map(
            |diorama_curve| DioramaCurveData {
                diorama_curve_activity: diorama_curve.vault_curve_activity,
                diorama_curve_channel: diorama_channel_format(diorama_curve.vault_curve_channel),
                diorama_curve_master: diorama_points_format(&diorama_curve.vault_curve_master),
                diorama_curve_red: diorama_points_format(&diorama_curve.vault_curve_red),
                diorama_curve_green: diorama_points_format(&diorama_curve.vault_curve_green),
                diorama_curve_blue: diorama_points_format(&diorama_curve.vault_curve_blue),
            },
        ),
    }
}

pub(super) fn diorama_color_parse(
    diorama_data: DioramaColorData,
) -> Result<DioramaColorRetention, DioramaStoreRefusal> {
    let diorama_curve = diorama_data
        .diorama_curve_retention
        .map(|diorama_item| {
            Ok(VaultCurve {
                vault_curve_activity: diorama_item.diorama_curve_activity,
                vault_curve_channel: diorama_channel_parse(diorama_item.diorama_curve_channel)?,
                vault_curve_master: diorama_points_parse(diorama_item.diorama_curve_master),
                vault_curve_red: diorama_points_parse(diorama_item.diorama_curve_red),
                vault_curve_green: diorama_points_parse(diorama_item.diorama_curve_green),
                vault_curve_blue: diorama_points_parse(diorama_item.diorama_curve_blue),
            })
        })
        .transpose()?;
    Ok(DioramaColorRetention {
        diorama_exposure_retention: diorama_data.diorama_exposure_retention.map(
            |(diorama_activity, diorama_value)| VaultExposure {
                vault_exposure_activity: diorama_activity,
                vault_exposure_value: f64::from_bits(diorama_value),
            },
        ),
        diorama_brightness_retention: diorama_data
            .diorama_brightness_retention
            .map(diorama_tone_parse),
        diorama_contrast_retention: diorama_data
            .diorama_contrast_retention
            .map(diorama_tone_parse),
        diorama_gamma_retention: diorama_data.diorama_gamma_retention.map(
            |(diorama_activity, diorama_values)| {
                let [
                    diorama_master,
                    diorama_red,
                    diorama_green,
                    diorama_blue,
                    diorama_highlight,
                ] = diorama_values.map(f64::from_bits);
                VaultGamma {
                    vault_gamma_activity: diorama_activity,
                    vault_gamma_master: diorama_master,
                    vault_gamma_red: diorama_red,
                    vault_gamma_green: diorama_green,
                    vault_gamma_blue: diorama_blue,
                    vault_gamma_highlight: diorama_highlight,
                }
            },
        ),
        diorama_saturation_retention: diorama_data
            .diorama_saturation_retention
            .map(diorama_tone_parse),
        diorama_curve_retention: diorama_curve,
    })
}

fn diorama_points_format(diorama_points: &[VaultCurvePoint]) -> Vec<DioramaPointData> {
    diorama_points
        .iter()
        .map(|diorama_point| DioramaPointData {
            diorama_point_id: diorama_point.vault_point_id,
            diorama_point_input: diorama_point.vault_point_input.to_bits(),
            diorama_point_output: diorama_point.vault_point_output.to_bits(),
        })
        .collect()
}

fn diorama_points_parse(diorama_points: Vec<DioramaPointData>) -> Vec<VaultCurvePoint> {
    diorama_points
        .into_iter()
        .map(|diorama_point| VaultCurvePoint {
            vault_point_id: diorama_point.diorama_point_id,
            vault_point_input: f64::from_bits(diorama_point.diorama_point_input),
            vault_point_output: f64::from_bits(diorama_point.diorama_point_output),
        })
        .collect()
}
