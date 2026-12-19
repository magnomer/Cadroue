use alloc::vec::Vec;

use super::{contract, vault};

macro_rules! vault_kind_convert {
    (
        $vault_build:ident, $vault_convert:ident,
        $vault_domain:path, $vault_contract:path,
        $($vault_variant:ident),+ $(,)?
    ) => {
        fn $vault_build(vault_value: $vault_domain) -> $vault_contract {
            match vault_value {
                $(<$vault_domain>::$vault_variant => <$vault_contract>::$vault_variant,)+
            }
        }
        fn $vault_convert(vault_value: $vault_contract) -> $vault_domain {
            match vault_value {
                $(<$vault_contract>::$vault_variant => <$vault_domain>::$vault_variant,)+
            }
        }
    };
}

macro_rules! vault_form_convert {
    (
        $vault_build:ident, $vault_convert:ident,
        $vault_domain:path, $vault_contract:path,
        $($vault_field:ident),+ $(,)?
    ) => {
        fn $vault_build(vault_item: $vault_domain) -> $vault_contract {
            $vault_contract { $($vault_field: vault_item.$vault_field,)+ }
        }
        fn $vault_convert(vault_item: $vault_contract) -> $vault_domain {
            $vault_domain { $($vault_field: vault_item.$vault_field,)+ }
        }
    };
    (@crop $vault_name:ident, $vault_from:path => $vault_to:path, $vault_rot:ident) => {
        fn $vault_name(vault_crop: $vault_from) -> $vault_to {
            $vault_to {
                vault_left_edge: vault_crop.vault_left_edge,
                vault_top_edge: vault_crop.vault_top_edge,
                vault_right_edge: vault_crop.vault_right_edge,
                vault_bottom_edge: vault_crop.vault_bottom_edge,
                vault_crop_rotation: $vault_rot(vault_crop.vault_crop_rotation),
                vault_horizontal_flip: vault_crop.vault_horizontal_flip,
                vault_vertical_flip: vault_crop.vault_vertical_flip,
                vault_crop_activation: vault_crop.vault_crop_activation,
                vault_ratio_fixation: vault_crop.vault_ratio_fixation,
                vault_ratio_tolerance: vault_crop.vault_ratio_tolerance,
                vault_ratio_width: vault_crop.vault_ratio_width,
                vault_ratio_height: vault_crop.vault_ratio_height,
            }
        }
    };
    (@balance $vault_name:ident, $vault_from:path => $vault_to:path, $vault_method:ident) => {
        fn $vault_name(vault_balance: $vault_from) -> $vault_to {
            $vault_to {
                vault_balance_activity: vault_balance.vault_balance_activity,
                vault_balance_method: $vault_method(vault_balance.vault_balance_method),
                vault_balance_saturation: vault_balance.vault_balance_saturation,
                vault_balance_gain: vault_balance.vault_balance_gain,
                vault_balance_sample: vault_balance.vault_balance_sample,
            }
        }
    };
}

vault_kind_convert!(
    vault_rotation_build,
    vault_rotation_convert,
    vault::VaultRotation,
    contract::VaultRotation,
    VaultRotationAbsence,
    VaultClockwiseRotation,
    VaultRotationHalf,
    VaultCounterclockwiseRotation,
);
vault_kind_convert!(
    vault_method_build,
    vault_method_convert,
    vault::VaultBalanceMethod,
    contract::VaultBalanceMethod,
    VaultBalanceAverage,
    VaultBalanceExtremum,
    VaultBalanceMedian,
    VaultBalanceManual,
);
vault_kind_convert!(
    vault_order_build,
    vault_order_convert,
    vault::VaultColorStage,
    contract::VaultColorStage,
    VaultColorBalance,
    VaultColorExposure,
    VaultColorBrightness,
    VaultColorContrast,
    VaultColorGamma,
    VaultColorSaturation,
    VaultColorCurve,
);
vault_kind_convert!(
    vault_channel_build,
    vault_channel_convert,
    vault::VaultChannel,
    contract::VaultChannel,
    VaultChannelMaster,
    VaultChannelRed,
    VaultChannelGreen,
    VaultChannelBlue,
);
vault_form_convert!(
    vault_exposure_build,
    vault_exposure_convert,
    vault::VaultExposure,
    contract::VaultExposure,
    vault_exposure_activity,
    vault_exposure_value,
);
vault_form_convert!(
    vault_tone_build,
    vault_tone_convert,
    vault::VaultTone,
    contract::VaultTone,
    vault_tone_activity,
    vault_tone_value,
);
vault_form_convert!(
    vault_gamma_build,
    vault_gamma_convert,
    vault::VaultGamma,
    contract::VaultGamma,
    vault_gamma_activity,
    vault_gamma_master,
    vault_gamma_red,
    vault_gamma_green,
    vault_gamma_blue,
    vault_gamma_highlight,
);
vault_form_convert!(
    vault_point_build,
    vault_point_convert,
    vault::VaultCurvePoint,
    contract::VaultCurvePoint,
    vault_point_id,
    vault_point_input,
    vault_point_output,
);
vault_form_convert!(
    @crop vault_crop_build, vault::VaultCropPlan => contract::VaultCropPlan, vault_rotation_build
);
vault_form_convert!(
    @crop vault_crop_convert,
    contract::VaultCropPlan => vault::VaultCropPlan,
    vault_rotation_convert
);
vault_form_convert!(
    @balance vault_balance_build, vault::VaultBalance => contract::VaultBalance, vault_method_build
);
vault_form_convert!(
    @balance vault_balance_convert,
    contract::VaultBalance => vault::VaultBalance,
    vault_method_convert
);

pub(super) fn vault_edit_convert(vault_input: &contract::VaultEditEntry) -> vault::VaultEditEntry {
    vault::VaultEditEntry {
        vault_edit_crop: vault_input.vault_edit_crop.map(vault_crop_convert),
        vault_edit_omission: vault_input.vault_edit_omission,
        vault_edit_balance: vault_input.vault_edit_balance.map(vault_balance_convert),
        vault_edit_color: vault_input
            .vault_edit_color
            .as_ref()
            .map(vault_color_convert),
        vault_edit_duration: vault_input.vault_edit_duration,
    }
}

pub(super) fn vault_draft_convert(vault_input: &contract::VaultEditDraft) -> vault::VaultEditDraft {
    vault::VaultEditDraft {
        vault_draft_crop: vault_input.vault_draft_crop.map(vault_crop_convert),
        vault_draft_omission: vault_input.vault_draft_omission,
        vault_draft_balance: vault_input.vault_draft_balance.map(vault_balance_convert),
        vault_draft_color: vault_input
            .vault_draft_color
            .as_ref()
            .map(vault_color_convert),
        vault_draft_duration: vault_input.vault_draft_duration,
    }
}

pub(super) fn vault_edit_build(vault_input: vault::VaultEditEntry) -> contract::VaultEditEntry {
    contract::VaultEditEntry {
        vault_edit_crop: vault_input.vault_edit_crop.map(vault_crop_build),
        vault_edit_omission: vault_input.vault_edit_omission,
        vault_edit_balance: vault_input.vault_edit_balance.map(vault_balance_build),
        vault_edit_color: vault_input.vault_edit_color.map(vault_color_build),
        vault_edit_duration: vault_input.vault_edit_duration,
    }
}

fn vault_color_convert(vault_color: &contract::VaultColor) -> vault::VaultColor {
    let vault_curve = &vault_color.vault_color_curve;
    vault::VaultColor {
        vault_color_order: vault_color
            .vault_color_order
            .iter()
            .copied()
            .map(vault_order_convert)
            .collect(),
        vault_color_exposure: vault_exposure_convert(vault_color.vault_color_exposure),
        vault_color_brightness: vault_tone_convert(vault_color.vault_color_brightness),
        vault_color_contrast: vault_tone_convert(vault_color.vault_color_contrast),
        vault_color_gamma: vault_gamma_convert(vault_color.vault_color_gamma),
        vault_color_saturation: vault_tone_convert(vault_color.vault_color_saturation),
        vault_color_curve: vault::VaultCurve {
            vault_curve_activity: vault_curve.vault_curve_activity,
            vault_curve_channel: vault_channel_convert(vault_curve.vault_curve_channel),
            vault_curve_master: vault_points_convert(&vault_curve.vault_curve_master),
            vault_curve_red: vault_points_convert(&vault_curve.vault_curve_red),
            vault_curve_green: vault_points_convert(&vault_curve.vault_curve_green),
            vault_curve_blue: vault_points_convert(&vault_curve.vault_curve_blue),
        },
    }
}

fn vault_color_build(vault_color: vault::VaultColor) -> contract::VaultColor {
    let vault_curve = vault_color.vault_color_curve;
    contract::VaultColor {
        vault_color_order: vault_color
            .vault_color_order
            .into_iter()
            .map(vault_order_build)
            .collect(),
        vault_color_exposure: vault_exposure_build(vault_color.vault_color_exposure),
        vault_color_brightness: vault_tone_build(vault_color.vault_color_brightness),
        vault_color_contrast: vault_tone_build(vault_color.vault_color_contrast),
        vault_color_gamma: vault_gamma_build(vault_color.vault_color_gamma),
        vault_color_saturation: vault_tone_build(vault_color.vault_color_saturation),
        vault_color_curve: contract::VaultCurve {
            vault_curve_activity: vault_curve.vault_curve_activity,
            vault_curve_channel: vault_channel_build(vault_curve.vault_curve_channel),
            vault_curve_master: vault_points_build(vault_curve.vault_curve_master),
            vault_curve_red: vault_points_build(vault_curve.vault_curve_red),
            vault_curve_green: vault_points_build(vault_curve.vault_curve_green),
            vault_curve_blue: vault_points_build(vault_curve.vault_curve_blue),
        },
    }
}

fn vault_points_convert(vault_points: &[contract::VaultCurvePoint]) -> Vec<vault::VaultCurvePoint> {
    vault_points
        .iter()
        .copied()
        .map(vault_point_convert)
        .collect()
}

fn vault_points_build(vault_points: Vec<vault::VaultCurvePoint>) -> Vec<contract::VaultCurvePoint> {
    vault_points.into_iter().map(vault_point_build).collect()
}
