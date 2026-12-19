use alloc::vec::Vec;
use cadroue_domain::{diorama::contract as domain, vault::contract as domain_vault};

use super::contract;
use super::retention::{
    diorama_audio_build, diorama_audio_convert, diorama_setting_build, diorama_setting_convert,
};
use crate::vault::contract as vault_contract;

macro_rules! diorama_kind_convert {
    (
        $diorama_build:ident, $diorama_convert:ident,
        $diorama_domain:path, $diorama_contract:path,
        $($diorama_variant:ident),+ $(,)?
    ) => {
        fn $diorama_build(diorama_value: $diorama_domain) -> $diorama_contract {
            match diorama_value {
                $(<$diorama_domain>::$diorama_variant => <$diorama_contract>::$diorama_variant,)+
            }
        }
        fn $diorama_convert(diorama_value: $diorama_contract) -> $diorama_domain {
            match diorama_value {
                $(<$diorama_contract>::$diorama_variant => <$diorama_domain>::$diorama_variant,)+
            }
        }
    };
}

macro_rules! diorama_form_convert {
    (
        $diorama_build:ident, $diorama_convert:ident,
        $diorama_domain:path, $diorama_contract:path,
        $($diorama_field:ident),+ $(,)?
    ) => {
        fn $diorama_build(diorama_item: $diorama_domain) -> $diorama_contract {
            $diorama_contract { $($diorama_field: diorama_item.$diorama_field,)+ }
        }
        fn $diorama_convert(diorama_item: $diorama_contract) -> $diorama_domain {
            $diorama_domain { $($diorama_field: diorama_item.$diorama_field,)+ }
        }
    };
    (
        @ref $diorama_build:ident, $diorama_convert:ident,
        $diorama_domain:path, $diorama_contract:path,
        copy: [$($diorama_copy:ident),*],
        clone: [$($diorama_clone:ident),*]
    ) => {
        fn $diorama_build(diorama_item: $diorama_domain) -> $diorama_contract {
            $diorama_contract {
                $($diorama_copy: diorama_item.$diorama_copy,)*
                $($diorama_clone: diorama_item.$diorama_clone,)*
            }
        }
        fn $diorama_convert(diorama_item: &$diorama_contract) -> $diorama_domain {
            $diorama_domain {
                $($diorama_copy: diorama_item.$diorama_copy,)*
                $($diorama_clone: diorama_item.$diorama_clone.clone(),)*
            }
        }
    };
    (
        @edit $diorama_name:ident,
        $diorama_from:path => $diorama_to:path,
        $diorama_vault:ident, $diorama_rot:ident, $diorama_crop:ident, $diorama_method:ident
    ) => {
        fn $diorama_name(diorama_edit: $diorama_from) -> $diorama_to {
            let diorama_plan = diorama_edit.diorama_edit_plan;
            $diorama_to {
                diorama_edit_plan: $diorama_vault::VaultCropPlan {
                    vault_left_edge: diorama_plan.vault_left_edge,
                    vault_top_edge: diorama_plan.vault_top_edge,
                    vault_right_edge: diorama_plan.vault_right_edge,
                    vault_bottom_edge: diorama_plan.vault_bottom_edge,
                    vault_crop_rotation: $diorama_rot(diorama_plan.vault_crop_rotation),
                    vault_horizontal_flip: diorama_plan.vault_horizontal_flip,
                    vault_vertical_flip: diorama_plan.vault_vertical_flip,
                    vault_crop_activation: diorama_plan.vault_crop_activation,
                    vault_ratio_fixation: diorama_plan.vault_ratio_fixation,
                    vault_ratio_tolerance: diorama_plan.vault_ratio_tolerance,
                    vault_ratio_width: diorama_plan.vault_ratio_width,
                    vault_ratio_height: diorama_plan.vault_ratio_height,
                },
                diorama_edit_retention: $diorama_crop(diorama_edit.diorama_edit_retention),
                diorama_edit_balance: diorama_edit.diorama_edit_balance.map(|diorama_balance| {
                    $diorama_vault::VaultBalance {
                        vault_balance_activity: diorama_balance.vault_balance_activity,
                        vault_balance_method: $diorama_method(diorama_balance.vault_balance_method),
                        vault_balance_saturation: diorama_balance.vault_balance_saturation,
                        vault_balance_gain: diorama_balance.vault_balance_gain,
                        vault_balance_sample: diorama_balance.vault_balance_sample,
                    }
                }),
            }
        }
    };
}

diorama_kind_convert!(
    diorama_rotation_build,
    diorama_rotation_convert,
    domain_vault::VaultRotation,
    vault_contract::VaultRotation,
    VaultRotationAbsence,
    VaultClockwiseRotation,
    VaultRotationHalf,
    VaultCounterclockwiseRotation,
);
diorama_kind_convert!(
    diorama_method_build,
    diorama_method_convert,
    domain_vault::VaultBalanceMethod,
    vault_contract::VaultBalanceMethod,
    VaultBalanceAverage,
    VaultBalanceExtremum,
    VaultBalanceMedian,
    VaultBalanceManual,
);
diorama_kind_convert!(
    diorama_channel_build,
    diorama_channel_convert,
    domain_vault::VaultChannel,
    vault_contract::VaultChannel,
    VaultChannelMaster,
    VaultChannelRed,
    VaultChannelGreen,
    VaultChannelBlue,
);
diorama_form_convert!(
    diorama_crop_build,
    diorama_crop_convert,
    domain::DioramaCropRetention,
    contract::DioramaCropRetention,
    diorama_crop_retention,
    diorama_skip_retention,
);
diorama_form_convert!(
    diorama_group_build,
    diorama_group_convert,
    domain::DioramaGroupRetention,
    contract::DioramaGroupRetention,
    diorama_group_mode,
    diorama_group_criterion,
    diorama_group_naming,
);
diorama_form_convert!(
    diorama_exposure_build,
    diorama_exposure_convert,
    domain_vault::VaultExposure,
    vault_contract::VaultExposure,
    vault_exposure_activity,
    vault_exposure_value,
);
diorama_form_convert!(
    diorama_tone_build,
    diorama_tone_convert,
    domain_vault::VaultTone,
    vault_contract::VaultTone,
    vault_tone_activity,
    vault_tone_value,
);
diorama_form_convert!(
    diorama_gamma_build,
    diorama_gamma_convert,
    domain_vault::VaultGamma,
    vault_contract::VaultGamma,
    vault_gamma_activity,
    vault_gamma_master,
    vault_gamma_red,
    vault_gamma_green,
    vault_gamma_blue,
    vault_gamma_highlight,
);
diorama_form_convert!(
    diorama_point_build,
    diorama_point_convert,
    domain_vault::VaultCurvePoint,
    vault_contract::VaultCurvePoint,
    vault_point_id,
    vault_point_input,
    vault_point_output,
);
diorama_form_convert!(
    @ref diorama_stage_build, diorama_stage_convert,
    domain::DioramaFixStage, contract::DioramaFixStage,
    copy: [diorama_fix_repair], clone: [diorama_fix_kind]
);
diorama_form_convert!(
    @ref diorama_salvage_build, diorama_salvage_convert,
    domain::DioramaFixSalvage, contract::DioramaFixSalvage,
    copy: [diorama_fix_flag], clone: [diorama_fix_form, diorama_fix_basis]
);
diorama_form_convert!(
    @edit diorama_edit_build,
    domain::DioramaEditRetention => contract::DioramaEditRetention,
    vault_contract, diorama_rotation_build, diorama_crop_build, diorama_method_build
);
diorama_form_convert!(
    @edit diorama_edit_convert,
    contract::DioramaEditRetention => domain::DioramaEditRetention,
    domain_vault, diorama_rotation_convert, diorama_crop_convert, diorama_method_convert
);

pub(super) fn diorama_inspector_build(
    diorama_inspector: domain::DioramaInspector,
) -> contract::DioramaInspector {
    contract::DioramaInspector {
        diorama_inspector_edit: diorama_inspector
            .diorama_inspector_edit
            .map(diorama_edit_build),
        diorama_inspector_color: diorama_inspector
            .diorama_inspector_color
            .map(diorama_color_build),
        diorama_inspector_fix: diorama_inspector.diorama_inspector_fix.map(|diorama_fix| {
            contract::DioramaFixRetention {
                diorama_fix_stage: diorama_fix
                    .diorama_fix_stage
                    .into_iter()
                    .map(diorama_stage_build)
                    .collect(),
                diorama_fix_salvage: diorama_fix.diorama_fix_salvage.map(diorama_salvage_build),
            }
        }),
        diorama_inspector_audio: diorama_inspector
            .diorama_inspector_audio
            .map(diorama_audio_build),
        diorama_inspector_detector: diorama_inspector.diorama_inspector_detector.map(
            |diorama_detector| contract::DioramaDetectorRetention {
                diorama_detector_item: diorama_detector
                    .diorama_detector_item
                    .into_iter()
                    .map(diorama_setting_build)
                    .collect(),
                diorama_detector_flag: diorama_detector.diorama_detector_flag,
            },
        ),
        diorama_inspector_group: diorama_inspector
            .diorama_inspector_group
            .map(diorama_group_build),
    }
}

pub(super) fn diorama_inspector_convert(
    diorama_inspector: &contract::DioramaInspector,
) -> domain::DioramaInspector {
    domain::DioramaInspector {
        diorama_inspector_edit: diorama_inspector
            .diorama_inspector_edit
            .map(diorama_edit_convert),
        diorama_inspector_color: diorama_inspector
            .diorama_inspector_color
            .as_ref()
            .map(diorama_color_convert),
        diorama_inspector_fix: diorama_inspector.diorama_inspector_fix.as_ref().map(
            |diorama_fix| domain::DioramaFixRetention {
                diorama_fix_stage: diorama_fix
                    .diorama_fix_stage
                    .iter()
                    .map(diorama_stage_convert)
                    .collect(),
                diorama_fix_salvage: diorama_fix
                    .diorama_fix_salvage
                    .as_ref()
                    .map(diorama_salvage_convert),
            },
        ),
        diorama_inspector_audio: diorama_inspector
            .diorama_inspector_audio
            .as_ref()
            .map(diorama_audio_convert),
        diorama_inspector_detector: diorama_inspector.diorama_inspector_detector.as_ref().map(
            |diorama_detector| domain::DioramaDetectorRetention {
                diorama_detector_item: diorama_detector
                    .diorama_detector_item
                    .iter()
                    .map(diorama_setting_convert)
                    .collect(),
                diorama_detector_flag: diorama_detector.diorama_detector_flag,
            },
        ),
        diorama_inspector_group: diorama_inspector
            .diorama_inspector_group
            .map(diorama_group_convert),
    }
}

fn diorama_color_build(
    diorama_color: domain::DioramaColorRetention,
) -> contract::DioramaColorRetention {
    contract::DioramaColorRetention {
        diorama_exposure_retention: diorama_color
            .diorama_exposure_retention
            .map(diorama_exposure_build),
        diorama_brightness_retention: diorama_color
            .diorama_brightness_retention
            .map(diorama_tone_build),
        diorama_contrast_retention: diorama_color
            .diorama_contrast_retention
            .map(diorama_tone_build),
        diorama_gamma_retention: diorama_color
            .diorama_gamma_retention
            .map(diorama_gamma_build),
        diorama_saturation_retention: diorama_color
            .diorama_saturation_retention
            .map(diorama_tone_build),
        diorama_curve_retention: diorama_color.diorama_curve_retention.map(|diorama_curve| {
            vault_contract::VaultCurve {
                vault_curve_activity: diorama_curve.vault_curve_activity,
                vault_curve_channel: diorama_channel_build(diorama_curve.vault_curve_channel),
                vault_curve_master: diorama_points_build(diorama_curve.vault_curve_master),
                vault_curve_red: diorama_points_build(diorama_curve.vault_curve_red),
                vault_curve_green: diorama_points_build(diorama_curve.vault_curve_green),
                vault_curve_blue: diorama_points_build(diorama_curve.vault_curve_blue),
            }
        }),
    }
}

fn diorama_color_convert(
    diorama_color: &contract::DioramaColorRetention,
) -> domain::DioramaColorRetention {
    domain::DioramaColorRetention {
        diorama_exposure_retention: diorama_color
            .diorama_exposure_retention
            .map(diorama_exposure_convert),
        diorama_brightness_retention: diorama_color
            .diorama_brightness_retention
            .map(diorama_tone_convert),
        diorama_contrast_retention: diorama_color
            .diorama_contrast_retention
            .map(diorama_tone_convert),
        diorama_gamma_retention: diorama_color
            .diorama_gamma_retention
            .map(diorama_gamma_convert),
        diorama_saturation_retention: diorama_color
            .diorama_saturation_retention
            .map(diorama_tone_convert),
        diorama_curve_retention: diorama_color.diorama_curve_retention.as_ref().map(
            |diorama_curve| domain_vault::VaultCurve {
                vault_curve_activity: diorama_curve.vault_curve_activity,
                vault_curve_channel: diorama_channel_convert(diorama_curve.vault_curve_channel),
                vault_curve_master: diorama_points_convert(&diorama_curve.vault_curve_master),
                vault_curve_red: diorama_points_convert(&diorama_curve.vault_curve_red),
                vault_curve_green: diorama_points_convert(&diorama_curve.vault_curve_green),
                vault_curve_blue: diorama_points_convert(&diorama_curve.vault_curve_blue),
            },
        ),
    }
}

fn diorama_points_build(
    diorama_points: Vec<domain_vault::VaultCurvePoint>,
) -> Vec<vault_contract::VaultCurvePoint> {
    diorama_points
        .into_iter()
        .map(diorama_point_build)
        .collect()
}

fn diorama_points_convert(
    diorama_points: &[vault_contract::VaultCurvePoint],
) -> Vec<domain_vault::VaultCurvePoint> {
    diorama_points
        .iter()
        .copied()
        .map(diorama_point_convert)
        .collect()
}
