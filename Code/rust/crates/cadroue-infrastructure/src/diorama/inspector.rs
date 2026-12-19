use alloc::{string::String, vec::Vec};

use cadroue_domain::diorama::contract::{
    DioramaCropRetention, DioramaEditRetention, DioramaFixRetention, DioramaFixSalvage,
    DioramaFixStage, DioramaGroupRetention, DioramaInspector, DioramaStoreRefusal,
};
use cadroue_domain::vault::contract::{
    VaultBalance, VaultBalanceMethod, VaultCropPlan, VaultRotation,
};
use serde::{Deserialize, Serialize};

use super::codec::diorama_code_build;
use super::color::{DioramaColorData, diorama_color_format, diorama_color_parse};
use super::retention::{
    DioramaAudioData, DioramaDetectorData, diorama_audio_format, diorama_audio_parse,
    diorama_detector_format, diorama_detector_parse,
};

diorama_code_build!(diorama_rotation_format, diorama_rotation_parse, VaultRotation, [
    VaultRotationAbsence => 0,
    VaultClockwiseRotation => 1,
    VaultRotationHalf => 2,
    VaultCounterclockwiseRotation => 3,
]);

diorama_code_build!(diorama_method_format, diorama_method_parse, VaultBalanceMethod, [
    VaultBalanceAverage => 0,
    VaultBalanceExtremum => 1,
    VaultBalanceMedian => 2,
    VaultBalanceManual => 3,
]);

#[derive(Serialize, Deserialize)]
struct DioramaCropData {
    diorama_left_edge: u32,
    diorama_top_edge: u32,
    diorama_right_edge: u32,
    diorama_bottom_edge: u32,
    diorama_crop_rotation: u8,
    diorama_horizontal_flip: bool,
    diorama_vertical_flip: bool,
    diorama_crop_activation: bool,
    diorama_ratio_fixation: bool,
    diorama_ratio_tolerance: bool,
    diorama_ratio_width: u32,
    diorama_ratio_height: u32,
}

#[derive(Serialize, Deserialize)]
struct DioramaBalanceData {
    diorama_balance_activity: bool,
    diorama_balance_method: u8,
    diorama_balance_saturation: u64,
    diorama_balance_gain: [u64; 3],
    diorama_balance_sample: Option<[u8; 3]>,
}

#[derive(Serialize, Deserialize)]
struct DioramaEditData {
    diorama_edit_plan: DioramaCropData,
    diorama_crop_retention: bool,
    diorama_skip_retention: bool,
    diorama_edit_balance: Option<DioramaBalanceData>,
}

#[derive(Serialize, Deserialize)]
struct DioramaStageData {
    diorama_fix_kind: String,
    diorama_fix_repair: bool,
}

#[derive(Serialize, Deserialize)]
struct DioramaSalvageData {
    diorama_fix_flag: bool,
    diorama_fix_form: String,
    diorama_fix_basis: String,
}

#[derive(Serialize, Deserialize)]
struct DioramaFixData {
    diorama_fix_stage: Vec<DioramaStageData>,
    diorama_fix_salvage: Option<DioramaSalvageData>,
}

#[derive(Serialize, Deserialize)]
struct DioramaGroupData {
    diorama_group_mode: u8,
    diorama_group_criterion: u8,
    diorama_group_naming: u8,
}

#[derive(Serialize, Deserialize)]
pub(super) struct DioramaInspectorData {
    diorama_inspector_edit: Option<DioramaEditData>,
    diorama_inspector_color: Option<DioramaColorData>,
    diorama_inspector_fix: Option<DioramaFixData>,
    diorama_inspector_audio: Option<DioramaAudioData>,
    diorama_inspector_detector: Option<DioramaDetectorData>,
    diorama_inspector_group: Option<DioramaGroupData>,
}

pub(super) fn diorama_inspector_format(
    diorama_inspector: &DioramaInspector,
) -> DioramaInspectorData {
    DioramaInspectorData {
        diorama_inspector_edit: diorama_inspector
            .diorama_inspector_edit
            .map(diorama_edit_format),
        diorama_inspector_color: diorama_inspector
            .diorama_inspector_color
            .as_ref()
            .map(diorama_color_format),
        diorama_inspector_fix: diorama_inspector.diorama_inspector_fix.as_ref().map(
            |diorama_fix| DioramaFixData {
                diorama_fix_stage: diorama_fix
                    .diorama_fix_stage
                    .iter()
                    .map(|diorama_stage| DioramaStageData {
                        diorama_fix_kind: diorama_stage.diorama_fix_kind.clone(),
                        diorama_fix_repair: diorama_stage.diorama_fix_repair,
                    })
                    .collect(),
                diorama_fix_salvage: diorama_fix.diorama_fix_salvage.as_ref().map(
                    |diorama_salvage| DioramaSalvageData {
                        diorama_fix_flag: diorama_salvage.diorama_fix_flag,
                        diorama_fix_form: diorama_salvage.diorama_fix_form.clone(),
                        diorama_fix_basis: diorama_salvage.diorama_fix_basis.clone(),
                    },
                ),
            },
        ),
        diorama_inspector_audio: diorama_inspector
            .diorama_inspector_audio
            .as_ref()
            .map(diorama_audio_format),
        diorama_inspector_detector: diorama_inspector
            .diorama_inspector_detector
            .as_ref()
            .map(diorama_detector_format),
        diorama_inspector_group: diorama_inspector
            .diorama_inspector_group
            .map(|diorama_group| DioramaGroupData {
                diorama_group_mode: diorama_group.diorama_group_mode,
                diorama_group_criterion: diorama_group.diorama_group_criterion,
                diorama_group_naming: diorama_group.diorama_group_naming,
            }),
    }
}

pub(super) fn diorama_inspector_parse(
    diorama_data: DioramaInspectorData,
) -> Result<DioramaInspector, DioramaStoreRefusal> {
    Ok(DioramaInspector {
        diorama_inspector_edit: diorama_data
            .diorama_inspector_edit
            .map(diorama_edit_parse)
            .transpose()?,
        diorama_inspector_color: diorama_data
            .diorama_inspector_color
            .map(diorama_color_parse)
            .transpose()?,
        diorama_inspector_fix: diorama_data.diorama_inspector_fix.map(|diorama_fix| {
            DioramaFixRetention {
                diorama_fix_stage: diorama_fix
                    .diorama_fix_stage
                    .into_iter()
                    .map(|diorama_stage| DioramaFixStage {
                        diorama_fix_kind: diorama_stage.diorama_fix_kind,
                        diorama_fix_repair: diorama_stage.diorama_fix_repair,
                    })
                    .collect(),
                diorama_fix_salvage: diorama_fix.diorama_fix_salvage.map(|diorama_salvage| {
                    DioramaFixSalvage {
                        diorama_fix_flag: diorama_salvage.diorama_fix_flag,
                        diorama_fix_form: diorama_salvage.diorama_fix_form,
                        diorama_fix_basis: diorama_salvage.diorama_fix_basis,
                    }
                }),
            }
        }),
        diorama_inspector_audio: diorama_data
            .diorama_inspector_audio
            .map(diorama_audio_parse)
            .transpose()?,
        diorama_inspector_detector: diorama_data
            .diorama_inspector_detector
            .map(diorama_detector_parse),
        diorama_inspector_group: diorama_data.diorama_inspector_group.map(|diorama_group| {
            DioramaGroupRetention {
                diorama_group_mode: diorama_group.diorama_group_mode,
                diorama_group_criterion: diorama_group.diorama_group_criterion,
                diorama_group_naming: diorama_group.diorama_group_naming,
            }
        }),
    })
}

fn diorama_edit_format(diorama_edit: DioramaEditRetention) -> DioramaEditData {
    let diorama_plan = diorama_edit.diorama_edit_plan;
    DioramaEditData {
        diorama_edit_plan: DioramaCropData {
            diorama_left_edge: diorama_plan.vault_left_edge,
            diorama_top_edge: diorama_plan.vault_top_edge,
            diorama_right_edge: diorama_plan.vault_right_edge,
            diorama_bottom_edge: diorama_plan.vault_bottom_edge,
            diorama_crop_rotation: diorama_rotation_format(diorama_plan.vault_crop_rotation),
            diorama_horizontal_flip: diorama_plan.vault_horizontal_flip,
            diorama_vertical_flip: diorama_plan.vault_vertical_flip,
            diorama_crop_activation: diorama_plan.vault_crop_activation,
            diorama_ratio_fixation: diorama_plan.vault_ratio_fixation,
            diorama_ratio_tolerance: diorama_plan.vault_ratio_tolerance,
            diorama_ratio_width: diorama_plan.vault_ratio_width,
            diorama_ratio_height: diorama_plan.vault_ratio_height,
        },
        diorama_crop_retention: diorama_edit.diorama_edit_retention.diorama_crop_retention,
        diorama_skip_retention: diorama_edit.diorama_edit_retention.diorama_skip_retention,
        diorama_edit_balance: diorama_edit.diorama_edit_balance.map(|diorama_balance| {
            DioramaBalanceData {
                diorama_balance_activity: diorama_balance.vault_balance_activity,
                diorama_balance_method: diorama_method_format(diorama_balance.vault_balance_method),
                diorama_balance_saturation: diorama_balance.vault_balance_saturation.to_bits(),
                diorama_balance_gain: diorama_balance.vault_balance_gain.map(f64::to_bits),
                diorama_balance_sample: diorama_balance.vault_balance_sample,
            }
        }),
    }
}

fn diorama_edit_parse(
    diorama_data: DioramaEditData,
) -> Result<DioramaEditRetention, DioramaStoreRefusal> {
    let diorama_plan = diorama_data.diorama_edit_plan;
    let diorama_rotation = diorama_rotation_parse(diorama_plan.diorama_crop_rotation)?;
    let diorama_balance = diorama_data
        .diorama_edit_balance
        .map(|diorama_item| {
            Ok(VaultBalance {
                vault_balance_activity: diorama_item.diorama_balance_activity,
                vault_balance_method: diorama_method_parse(diorama_item.diorama_balance_method)?,
                vault_balance_saturation: f64::from_bits(diorama_item.diorama_balance_saturation),
                vault_balance_gain: diorama_item.diorama_balance_gain.map(f64::from_bits),
                vault_balance_sample: diorama_item.diorama_balance_sample,
            })
        })
        .transpose()?;
    Ok(DioramaEditRetention {
        diorama_edit_plan: VaultCropPlan {
            vault_left_edge: diorama_plan.diorama_left_edge,
            vault_top_edge: diorama_plan.diorama_top_edge,
            vault_right_edge: diorama_plan.diorama_right_edge,
            vault_bottom_edge: diorama_plan.diorama_bottom_edge,
            vault_crop_rotation: diorama_rotation,
            vault_horizontal_flip: diorama_plan.diorama_horizontal_flip,
            vault_vertical_flip: diorama_plan.diorama_vertical_flip,
            vault_crop_activation: diorama_plan.diorama_crop_activation,
            vault_ratio_fixation: diorama_plan.diorama_ratio_fixation,
            vault_ratio_tolerance: diorama_plan.diorama_ratio_tolerance,
            vault_ratio_width: diorama_plan.diorama_ratio_width,
            vault_ratio_height: diorama_plan.diorama_ratio_height,
        },
        diorama_edit_retention: DioramaCropRetention {
            diorama_crop_retention: diorama_data.diorama_crop_retention,
            diorama_skip_retention: diorama_data.diorama_skip_retention,
        },
        diorama_edit_balance: diorama_balance,
    })
}
