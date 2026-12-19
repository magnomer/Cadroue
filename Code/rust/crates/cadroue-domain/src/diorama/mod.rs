pub mod contract;

use crate::diorama::contract::{
    DioramaContract, DioramaDocument, DioramaInspector, DioramaStoreRefusal, DioramaTab,
};
use crate::vault::contract::{VaultAudioStage, VaultAudioValue};

pub struct DioramaEntrance;

impl DioramaContract for DioramaEntrance {
    fn diorama_name_check(diorama_name: &str) -> Result<(), DioramaStoreRefusal> {
        if diorama_name.trim().is_empty() || diorama_name.contains('\0') {
            return Err(DioramaStoreRefusal::DioramaNameRefusal);
        }
        Ok(())
    }

    fn diorama_scene_check(diorama_document: &DioramaDocument) -> Result<(), DioramaStoreRefusal> {
        if diorama_document.diorama_revision == 0
            || !diorama_document
                .diorama_tab_list
                .iter()
                .all(diorama_tab_check)
        {
            return Err(DioramaStoreRefusal::DioramaInvalidRefusal);
        }
        Ok(())
    }
}

fn diorama_floats_check(diorama_values: &[f64]) -> bool {
    diorama_values
        .iter()
        .all(|diorama_value| diorama_value.is_finite())
}

fn diorama_tab_check(diorama_tab: &DioramaTab) -> bool {
    diorama_floats_check(&diorama_tab.diorama_tab_entry.diorama_panel_width)
        && diorama_tab
            .diorama_tab_media
            .as_ref()
            .and_then(|diorama_media| diorama_media.diorama_media_volume)
            .is_none_or(f64::is_finite)
        && diorama_tab
            .diorama_tab_entry
            .diorama_detail
            .diorama_detail_inspector
            .as_ref()
            .is_none_or(diorama_inspector_check)
}

fn diorama_inspector_check(diorama_inspector: &DioramaInspector) -> bool {
    let diorama_balance = diorama_inspector
        .diorama_inspector_edit
        .as_ref()
        .and_then(|diorama_edit| diorama_edit.diorama_edit_balance)
        .is_none_or(|diorama_balance| {
            diorama_balance.vault_balance_saturation.is_finite()
                && diorama_floats_check(&diorama_balance.vault_balance_gain)
        });
    let diorama_color = diorama_inspector
        .diorama_inspector_color
        .as_ref()
        .is_none_or(|diorama_color| {
            diorama_color
                .diorama_exposure_retention
                .is_none_or(|diorama_exposure| diorama_exposure.vault_exposure_value.is_finite())
                && diorama_color
                    .diorama_brightness_retention
                    .is_none_or(|diorama_tone| diorama_tone.vault_tone_value.is_finite())
                && diorama_color
                    .diorama_contrast_retention
                    .is_none_or(|diorama_tone| diorama_tone.vault_tone_value.is_finite())
                && diorama_color
                    .diorama_gamma_retention
                    .is_none_or(|diorama_gamma| {
                        diorama_floats_check(&[
                            diorama_gamma.vault_gamma_master,
                            diorama_gamma.vault_gamma_red,
                            diorama_gamma.vault_gamma_green,
                            diorama_gamma.vault_gamma_blue,
                            diorama_gamma.vault_gamma_highlight,
                        ])
                    })
                && diorama_color
                    .diorama_saturation_retention
                    .is_none_or(|diorama_tone| diorama_tone.vault_tone_value.is_finite())
                && diorama_color
                    .diorama_curve_retention
                    .as_ref()
                    .is_none_or(|diorama_curve| {
                        diorama_curve
                            .vault_curve_master
                            .iter()
                            .chain(diorama_curve.vault_curve_red.iter())
                            .chain(diorama_curve.vault_curve_green.iter())
                            .chain(diorama_curve.vault_curve_blue.iter())
                            .all(|diorama_point| {
                                diorama_point.vault_point_input.is_finite()
                                    && diorama_point.vault_point_output.is_finite()
                            })
                    })
        });
    let diorama_audio = diorama_inspector
        .diorama_inspector_audio
        .as_ref()
        .is_none_or(|diorama_audio| {
            diorama_audio
                .vault_retention_stage
                .iter()
                .all(diorama_stage_check)
        });
    let diorama_detector = diorama_inspector
        .diorama_inspector_detector
        .as_ref()
        .is_none_or(|diorama_detector| {
            diorama_detector
                .diorama_detector_item
                .iter()
                .all(|diorama_setting| {
                    diorama_floats_check(&[
                        diorama_setting.vault_setting_minimum,
                        diorama_setting.vault_setting_coverage,
                        diorama_setting.vault_setting_tolerance,
                        diorama_setting.vault_setting_sensitivity,
                        diorama_setting.vault_setting_threshold,
                        diorama_setting.vault_setting_interval,
                        diorama_setting.vault_setting_hue,
                        diorama_setting.vault_setting_saturation,
                        diorama_setting.vault_setting_brightness,
                    ])
                })
        });
    diorama_balance && diorama_color && diorama_audio && diorama_detector
}

fn diorama_stage_check(diorama_stage: &VaultAudioStage) -> bool {
    match &diorama_stage.vault_stage_value {
        VaultAudioValue::VaultHighpassValue(diorama_value)
        | VaultAudioValue::VaultLowpassValue(diorama_value) => diorama_floats_check(diorama_value),
        VaultAudioValue::VaultNoiseValue(diorama_value) => diorama_floats_check(diorama_value),
        VaultAudioValue::VaultVolumeValue(diorama_value) => diorama_value.is_finite(),
        VaultAudioValue::VaultLevelingValue(diorama_level, diorama_peak) => {
            diorama_level.is_finite() && diorama_floats_check(diorama_peak)
        }
        VaultAudioValue::VaultEqualizerValue(diorama_values) => {
            diorama_floats_check(diorama_values)
        }
    }
}
