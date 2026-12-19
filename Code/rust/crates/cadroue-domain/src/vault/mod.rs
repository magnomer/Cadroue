pub mod contract;

use alloc::string::String;

use self::contract::{
    VaultAudioEntry, VaultAudioStage, VaultAudioValue, VaultBalance, VaultColor, VaultContract,
    VaultCurvePoint, VaultDetectorEntry, VaultDetectorSetting, VaultEditDraft, VaultEditEntry,
    VaultFailure,
};

pub struct VaultEntrance;

impl VaultContract for VaultEntrance {
    fn vault_path_check(vault_path: &str) -> Result<(), VaultFailure> {
        if vault_path.trim().is_empty() {
            return Err(VaultFailure::VaultPathFailure(String::from(
                "vault path is empty",
            )));
        }
        if vault_path.contains('\0') {
            return Err(VaultFailure::VaultPathFailure(String::from(
                "vault path contains a null byte",
            )));
        }
        Ok(())
    }

    fn vault_audio_check(vault_entry: &VaultAudioEntry) -> Result<(), VaultFailure> {
        let vault_validity = vault_entry
            .vault_audio_plan
            .vault_audio_stage
            .iter()
            .all(vault_stage_check)
            && vault_entry
                .vault_audio_retention
                .as_ref()
                .is_none_or(|vault_retention| {
                    vault_retention
                        .vault_retention_stage
                        .iter()
                        .all(vault_stage_check)
                });
        if vault_validity {
            Ok(())
        } else {
            Err(VaultFailure::VaultInvalidFailure)
        }
    }

    fn vault_edit_check(vault_entry: &VaultEditEntry) -> Result<(), VaultFailure> {
        vault_visual_check(
            vault_entry.vault_edit_balance.as_ref(),
            vault_entry.vault_edit_color.as_ref(),
        )
    }

    fn vault_draft_check(vault_draft: &VaultEditDraft) -> Result<(), VaultFailure> {
        vault_visual_check(
            vault_draft.vault_draft_balance.as_ref(),
            vault_draft.vault_draft_color.as_ref(),
        )
    }

    fn vault_edit_apply(
        vault_base: Option<VaultEditEntry>,
        vault_draft: &VaultEditDraft,
    ) -> VaultEditEntry {
        let vault_entry = vault_base.unwrap_or_default();
        VaultEditEntry {
            vault_edit_crop: vault_draft.vault_draft_crop.or(vault_entry.vault_edit_crop),
            vault_edit_omission: vault_draft
                .vault_draft_omission
                .or(vault_entry.vault_edit_omission),
            vault_edit_balance: vault_draft
                .vault_draft_balance
                .or(vault_entry.vault_edit_balance),
            vault_edit_color: vault_draft
                .vault_draft_color
                .clone()
                .or(vault_entry.vault_edit_color),
            vault_edit_duration: vault_draft
                .vault_draft_duration
                .or(vault_entry.vault_edit_duration),
        }
    }

    fn vault_detector_check(vault_entry: &VaultDetectorEntry) -> Result<(), VaultFailure> {
        if vault_entry
            .vault_detector_item
            .iter()
            .all(vault_setting_check)
        {
            Ok(())
        } else {
            Err(VaultFailure::VaultInvalidFailure)
        }
    }
}

fn vault_finite_check(vault_values: &[f64]) -> bool {
    vault_values
        .iter()
        .all(|vault_value| vault_value.is_finite())
}

fn vault_stage_check(vault_stage: &VaultAudioStage) -> bool {
    match &vault_stage.vault_stage_value {
        VaultAudioValue::VaultHighpassValue(vault_value)
        | VaultAudioValue::VaultLowpassValue(vault_value) => vault_finite_check(vault_value),
        VaultAudioValue::VaultNoiseValue(vault_value) => vault_finite_check(vault_value),
        VaultAudioValue::VaultVolumeValue(vault_value) => vault_value.is_finite(),
        VaultAudioValue::VaultLevelingValue(vault_value, vault_peak) => {
            vault_value.is_finite() && vault_finite_check(vault_peak)
        }
        VaultAudioValue::VaultEqualizerValue(vault_value) => vault_finite_check(vault_value),
    }
}

fn vault_visual_check(
    vault_balance: Option<&VaultBalance>,
    vault_color: Option<&VaultColor>,
) -> Result<(), VaultFailure> {
    if vault_balance.is_none_or(vault_balance_check) && vault_color.is_none_or(vault_color_check) {
        Ok(())
    } else {
        Err(VaultFailure::VaultInvalidFailure)
    }
}

fn vault_balance_check(vault_balance: &VaultBalance) -> bool {
    vault_balance.vault_balance_saturation.is_finite()
        && vault_finite_check(&vault_balance.vault_balance_gain)
}

fn vault_color_check(vault_color: &VaultColor) -> bool {
    let vault_gamma = &vault_color.vault_color_gamma;
    let vault_curve = &vault_color.vault_color_curve;
    vault_finite_check(&[
        vault_color.vault_color_exposure.vault_exposure_value,
        vault_color.vault_color_brightness.vault_tone_value,
        vault_color.vault_color_contrast.vault_tone_value,
        vault_gamma.vault_gamma_master,
        vault_gamma.vault_gamma_red,
        vault_gamma.vault_gamma_green,
        vault_gamma.vault_gamma_blue,
        vault_gamma.vault_gamma_highlight,
        vault_color.vault_color_saturation.vault_tone_value,
    ]) && [
        &vault_curve.vault_curve_master,
        &vault_curve.vault_curve_red,
        &vault_curve.vault_curve_green,
        &vault_curve.vault_curve_blue,
    ]
    .into_iter()
    .all(|vault_points| vault_points.iter().all(vault_point_check))
}

fn vault_point_check(vault_point: &VaultCurvePoint) -> bool {
    vault_point.vault_point_input.is_finite() && vault_point.vault_point_output.is_finite()
}

fn vault_setting_check(vault_setting: &VaultDetectorSetting) -> bool {
    vault_finite_check(&[
        vault_setting.vault_setting_minimum,
        vault_setting.vault_setting_coverage,
        vault_setting.vault_setting_tolerance,
        vault_setting.vault_setting_sensitivity,
        vault_setting.vault_setting_threshold,
        vault_setting.vault_setting_interval,
        vault_setting.vault_setting_hue,
        vault_setting.vault_setting_saturation,
        vault_setting.vault_setting_brightness,
    ])
}
