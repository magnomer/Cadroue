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
        @ref $vault_build:ident, $vault_convert:ident,
        $vault_domain:path, $vault_contract:path,
        copy: [$($vault_copy:ident),*],
        clone: [$($vault_clone:ident),*]
    ) => {
        fn $vault_build(vault_item: $vault_domain) -> $vault_contract {
            $vault_contract {
                $($vault_copy: vault_item.$vault_copy,)*
                $($vault_clone: vault_item.$vault_clone,)*
            }
        }
        fn $vault_convert(vault_item: &$vault_contract) -> $vault_domain {
            $vault_domain {
                $($vault_copy: vault_item.$vault_copy,)*
                $($vault_clone: vault_item.$vault_clone.clone(),)*
            }
        }
    };
}

vault_kind_convert!(
    vault_kind_build,
    vault_kind_convert,
    vault::VaultStageKind,
    contract::VaultStageKind,
    VaultStageHighpass,
    VaultStageLowpass,
    VaultStageNoise,
    VaultStageEqualizer,
    VaultStageVolume,
    VaultStageLeveling,
);
vault_form_convert!(
    @ref vault_setting_build, vault_setting_convert,
    vault::VaultDetectorSetting, contract::VaultDetectorSetting,
    copy: [
        vault_setting_kind, vault_setting_activation, vault_setting_mode,
        vault_setting_minimum, vault_setting_coverage, vault_setting_tolerance,
        vault_setting_sensitivity, vault_setting_threshold, vault_setting_interval,
        vault_setting_hue, vault_setting_saturation, vault_setting_brightness
    ],
    clone: [vault_setting_profile]
);

pub(super) fn vault_failure_convert(vault_failure: vault::VaultFailure) -> contract::VaultFailure {
    match vault_failure {
        vault::VaultFailure::VaultPathFailure(vault_error) => {
            contract::VaultFailure::VaultPathFailure(vault_error)
        }
        vault::VaultFailure::VaultInvalidFailure => contract::VaultFailure::VaultInvalidFailure,
        vault::VaultFailure::VaultCorruptFailure => contract::VaultFailure::VaultCorruptFailure,
        vault::VaultFailure::VaultStorageFailure(vault_error) => {
            contract::VaultFailure::VaultStorageFailure(vault_error)
        }
    }
}

pub(super) fn vault_entry_convert(
    vault_input: &contract::VaultAudioEntry,
) -> vault::VaultAudioEntry {
    let vault_plan = &vault_input.vault_audio_plan;
    vault::VaultAudioEntry {
        vault_audio_plan: vault::VaultAudioPlan {
            vault_audio_skip: vault_plan.vault_audio_skip,
            vault_audio_stage: vault_plan
                .vault_audio_stage
                .iter()
                .map(vault_stage_convert)
                .collect(),
        },
        vault_audio_retention: vault_input
            .vault_audio_retention
            .as_ref()
            .map(|vault_retention| vault::VaultAudioRetention {
                vault_retention_stage: vault_retention
                    .vault_retention_stage
                    .iter()
                    .map(vault_stage_convert)
                    .collect(),
                vault_retention_skip: vault_retention.vault_retention_skip,
                vault_retention_order: vault_retention
                    .vault_retention_order
                    .iter()
                    .copied()
                    .map(vault_kind_convert)
                    .collect(),
            }),
    }
}

pub(super) fn vault_entry_build(vault_input: vault::VaultAudioEntry) -> contract::VaultAudioEntry {
    let vault_plan = vault_input.vault_audio_plan;
    contract::VaultAudioEntry {
        vault_audio_plan: contract::VaultAudioPlan {
            vault_audio_skip: vault_plan.vault_audio_skip,
            vault_audio_stage: vault_plan
                .vault_audio_stage
                .into_iter()
                .map(vault_stage_build)
                .collect(),
        },
        vault_audio_retention: vault_input.vault_audio_retention.map(|vault_retention| {
            contract::VaultAudioRetention {
                vault_retention_stage: vault_retention
                    .vault_retention_stage
                    .into_iter()
                    .map(vault_stage_build)
                    .collect(),
                vault_retention_skip: vault_retention.vault_retention_skip,
                vault_retention_order: vault_retention
                    .vault_retention_order
                    .into_iter()
                    .map(vault_kind_build)
                    .collect(),
            }
        }),
    }
}

fn vault_stage_convert(vault_stage: &contract::VaultAudioStage) -> vault::VaultAudioStage {
    vault::VaultAudioStage {
        vault_stage_activity: vault_stage.vault_stage_activity,
        vault_stage_value: match &vault_stage.vault_stage_value {
            contract::VaultAudioValue::VaultHighpassValue(vault_value) => {
                vault::VaultAudioValue::VaultHighpassValue(*vault_value)
            }
            contract::VaultAudioValue::VaultLowpassValue(vault_value) => {
                vault::VaultAudioValue::VaultLowpassValue(*vault_value)
            }
            contract::VaultAudioValue::VaultNoiseValue(vault_value) => {
                vault::VaultAudioValue::VaultNoiseValue(*vault_value)
            }
            contract::VaultAudioValue::VaultEqualizerValue(vault_value) => {
                vault::VaultAudioValue::VaultEqualizerValue(vault_value.clone())
            }
            contract::VaultAudioValue::VaultVolumeValue(vault_value) => {
                vault::VaultAudioValue::VaultVolumeValue(*vault_value)
            }
            contract::VaultAudioValue::VaultLevelingValue(vault_level, vault_peak) => {
                vault::VaultAudioValue::VaultLevelingValue(*vault_level, *vault_peak)
            }
        },
    }
}

fn vault_stage_build(vault_stage: vault::VaultAudioStage) -> contract::VaultAudioStage {
    contract::VaultAudioStage {
        vault_stage_activity: vault_stage.vault_stage_activity,
        vault_stage_value: match vault_stage.vault_stage_value {
            vault::VaultAudioValue::VaultHighpassValue(vault_value) => {
                contract::VaultAudioValue::VaultHighpassValue(vault_value)
            }
            vault::VaultAudioValue::VaultLowpassValue(vault_value) => {
                contract::VaultAudioValue::VaultLowpassValue(vault_value)
            }
            vault::VaultAudioValue::VaultNoiseValue(vault_value) => {
                contract::VaultAudioValue::VaultNoiseValue(vault_value)
            }
            vault::VaultAudioValue::VaultEqualizerValue(vault_value) => {
                contract::VaultAudioValue::VaultEqualizerValue(vault_value)
            }
            vault::VaultAudioValue::VaultVolumeValue(vault_value) => {
                contract::VaultAudioValue::VaultVolumeValue(vault_value)
            }
            vault::VaultAudioValue::VaultLevelingValue(vault_level, vault_peak) => {
                contract::VaultAudioValue::VaultLevelingValue(vault_level, vault_peak)
            }
        },
    }
}

pub(super) fn vault_detector_convert(
    vault_input: &contract::VaultDetectorEntry,
) -> vault::VaultDetectorEntry {
    vault::VaultDetectorEntry {
        vault_detector_item: vault_input
            .vault_detector_item
            .iter()
            .map(vault_setting_convert)
            .collect(),
    }
}

pub(super) fn vault_detector_build(
    vault_input: vault::VaultDetectorEntry,
) -> contract::VaultDetectorEntry {
    contract::VaultDetectorEntry {
        vault_detector_item: vault_input
            .vault_detector_item
            .into_iter()
            .map(vault_setting_build)
            .collect(),
    }
}
