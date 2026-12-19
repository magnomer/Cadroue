use cadroue_domain::vault::contract as domain_vault;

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

diorama_kind_convert!(
    diorama_order_build,
    diorama_order_convert,
    domain_vault::VaultStageKind,
    vault_contract::VaultStageKind,
    VaultStageHighpass,
    VaultStageLowpass,
    VaultStageNoise,
    VaultStageEqualizer,
    VaultStageVolume,
    VaultStageLeveling,
);

pub(super) fn diorama_audio_build(
    diorama_audio: domain_vault::VaultAudioRetention,
) -> vault_contract::VaultAudioRetention {
    vault_contract::VaultAudioRetention {
        vault_retention_stage: diorama_audio
            .vault_retention_stage
            .into_iter()
            .map(|diorama_stage| vault_contract::VaultAudioStage {
                vault_stage_activity: diorama_stage.vault_stage_activity,
                vault_stage_value: match diorama_stage.vault_stage_value {
                    domain_vault::VaultAudioValue::VaultHighpassValue(diorama_value) => {
                        vault_contract::VaultAudioValue::VaultHighpassValue(diorama_value)
                    }
                    domain_vault::VaultAudioValue::VaultLowpassValue(diorama_value) => {
                        vault_contract::VaultAudioValue::VaultLowpassValue(diorama_value)
                    }
                    domain_vault::VaultAudioValue::VaultNoiseValue(diorama_value) => {
                        vault_contract::VaultAudioValue::VaultNoiseValue(diorama_value)
                    }
                    domain_vault::VaultAudioValue::VaultEqualizerValue(diorama_value) => {
                        vault_contract::VaultAudioValue::VaultEqualizerValue(diorama_value)
                    }
                    domain_vault::VaultAudioValue::VaultVolumeValue(diorama_value) => {
                        vault_contract::VaultAudioValue::VaultVolumeValue(diorama_value)
                    }
                    domain_vault::VaultAudioValue::VaultLevelingValue(
                        diorama_level,
                        diorama_peak,
                    ) => vault_contract::VaultAudioValue::VaultLevelingValue(
                        diorama_level,
                        diorama_peak,
                    ),
                },
            })
            .collect(),
        vault_retention_skip: diorama_audio.vault_retention_skip,
        vault_retention_order: diorama_audio
            .vault_retention_order
            .into_iter()
            .map(diorama_order_build)
            .collect(),
    }
}

pub(super) fn diorama_audio_convert(
    diorama_audio: &vault_contract::VaultAudioRetention,
) -> domain_vault::VaultAudioRetention {
    domain_vault::VaultAudioRetention {
        vault_retention_stage: diorama_audio
            .vault_retention_stage
            .iter()
            .map(|diorama_stage| domain_vault::VaultAudioStage {
                vault_stage_activity: diorama_stage.vault_stage_activity,
                vault_stage_value: match &diorama_stage.vault_stage_value {
                    vault_contract::VaultAudioValue::VaultHighpassValue(diorama_value) => {
                        domain_vault::VaultAudioValue::VaultHighpassValue(*diorama_value)
                    }
                    vault_contract::VaultAudioValue::VaultLowpassValue(diorama_value) => {
                        domain_vault::VaultAudioValue::VaultLowpassValue(*diorama_value)
                    }
                    vault_contract::VaultAudioValue::VaultNoiseValue(diorama_value) => {
                        domain_vault::VaultAudioValue::VaultNoiseValue(*diorama_value)
                    }
                    vault_contract::VaultAudioValue::VaultEqualizerValue(diorama_value) => {
                        domain_vault::VaultAudioValue::VaultEqualizerValue(diorama_value.clone())
                    }
                    vault_contract::VaultAudioValue::VaultVolumeValue(diorama_value) => {
                        domain_vault::VaultAudioValue::VaultVolumeValue(*diorama_value)
                    }
                    vault_contract::VaultAudioValue::VaultLevelingValue(
                        diorama_level,
                        diorama_peak,
                    ) => domain_vault::VaultAudioValue::VaultLevelingValue(
                        *diorama_level,
                        *diorama_peak,
                    ),
                },
            })
            .collect(),
        vault_retention_skip: diorama_audio.vault_retention_skip,
        vault_retention_order: diorama_audio
            .vault_retention_order
            .iter()
            .copied()
            .map(diorama_order_convert)
            .collect(),
    }
}

pub(super) fn diorama_setting_build(
    diorama_setting: domain_vault::VaultDetectorSetting,
) -> vault_contract::VaultDetectorSetting {
    vault_contract::VaultDetectorSetting {
        vault_setting_kind: diorama_setting.vault_setting_kind,
        vault_setting_activation: diorama_setting.vault_setting_activation,
        vault_setting_mode: diorama_setting.vault_setting_mode,
        vault_setting_profile: diorama_setting.vault_setting_profile,
        vault_setting_minimum: diorama_setting.vault_setting_minimum,
        vault_setting_coverage: diorama_setting.vault_setting_coverage,
        vault_setting_tolerance: diorama_setting.vault_setting_tolerance,
        vault_setting_sensitivity: diorama_setting.vault_setting_sensitivity,
        vault_setting_threshold: diorama_setting.vault_setting_threshold,
        vault_setting_interval: diorama_setting.vault_setting_interval,
        vault_setting_hue: diorama_setting.vault_setting_hue,
        vault_setting_saturation: diorama_setting.vault_setting_saturation,
        vault_setting_brightness: diorama_setting.vault_setting_brightness,
    }
}

pub(super) fn diorama_setting_convert(
    diorama_setting: &vault_contract::VaultDetectorSetting,
) -> domain_vault::VaultDetectorSetting {
    domain_vault::VaultDetectorSetting {
        vault_setting_kind: diorama_setting.vault_setting_kind,
        vault_setting_activation: diorama_setting.vault_setting_activation,
        vault_setting_mode: diorama_setting.vault_setting_mode,
        vault_setting_profile: diorama_setting.vault_setting_profile.clone(),
        vault_setting_minimum: diorama_setting.vault_setting_minimum,
        vault_setting_coverage: diorama_setting.vault_setting_coverage,
        vault_setting_tolerance: diorama_setting.vault_setting_tolerance,
        vault_setting_sensitivity: diorama_setting.vault_setting_sensitivity,
        vault_setting_threshold: diorama_setting.vault_setting_threshold,
        vault_setting_interval: diorama_setting.vault_setting_interval,
        vault_setting_hue: diorama_setting.vault_setting_hue,
        vault_setting_saturation: diorama_setting.vault_setting_saturation,
        vault_setting_brightness: diorama_setting.vault_setting_brightness,
    }
}
