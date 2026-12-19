use alloc::{string::String, vec, vec::Vec};

use cadroue_domain::diorama::contract::{DioramaDetectorRetention, DioramaStoreRefusal};
use cadroue_domain::vault::contract::{
    VaultAudioRetention, VaultAudioStage, VaultAudioValue, VaultDetectorSetting, VaultStageKind,
};
use serde::{Deserialize, Serialize};

use super::codec::diorama_code_build;

diorama_code_build!(diorama_stage_format, diorama_stage_parse, VaultStageKind, [
    VaultStageHighpass => 0,
    VaultStageLowpass => 1,
    VaultStageNoise => 2,
    VaultStageEqualizer => 3,
    VaultStageVolume => 4,
    VaultStageLeveling => 5,
]);

#[derive(Serialize, Deserialize)]
struct DioramaSoundData {
    diorama_stage_activity: bool,
    diorama_stage_kind: u8,
    diorama_stage_value: Vec<u64>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct DioramaAudioData {
    diorama_retention_stage: Vec<DioramaSoundData>,
    diorama_retention_skip: Option<bool>,
    diorama_retention_order: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
struct DioramaSettingData {
    diorama_setting_kind: i32,
    diorama_setting_activation: bool,
    diorama_setting_mode: i32,
    diorama_setting_profile: String,
    diorama_setting_minimum: u64,
    diorama_setting_coverage: u64,
    diorama_setting_tolerance: u64,
    diorama_setting_sensitivity: u64,
    diorama_setting_threshold: u64,
    diorama_setting_interval: u64,
    diorama_setting_hue: u64,
    diorama_setting_saturation: u64,
    diorama_setting_brightness: u64,
}

#[derive(Serialize, Deserialize)]
pub(super) struct DioramaDetectorData {
    diorama_detector_item: Vec<DioramaSettingData>,
    diorama_detector_flag: bool,
}

fn diorama_bits_format(diorama_values: &[f64]) -> Vec<u64> {
    diorama_values.iter().copied().map(f64::to_bits).collect()
}

fn diorama_bits_parse<const DIORAMA_COUNT: usize>(
    diorama_list: &[u64],
) -> Result<[f64; DIORAMA_COUNT], DioramaStoreRefusal> {
    <[u64; DIORAMA_COUNT]>::try_from(diorama_list)
        .map_err(|_| DioramaStoreRefusal::DioramaCorruptRefusal)
        .map(|diorama_bits| diorama_bits.map(f64::from_bits))
}

pub(super) fn diorama_audio_format(diorama_audio: &VaultAudioRetention) -> DioramaAudioData {
    DioramaAudioData {
        diorama_retention_stage: diorama_audio
            .vault_retention_stage
            .iter()
            .map(|diorama_stage| {
                let (diorama_kind, diorama_values) = match &diorama_stage.vault_stage_value {
                    VaultAudioValue::VaultHighpassValue(diorama_value) => {
                        (0, diorama_bits_format(diorama_value))
                    }
                    VaultAudioValue::VaultLowpassValue(diorama_value) => {
                        (1, diorama_bits_format(diorama_value))
                    }
                    VaultAudioValue::VaultNoiseValue(diorama_value) => {
                        (2, diorama_bits_format(diorama_value))
                    }
                    VaultAudioValue::VaultEqualizerValue(diorama_list) => {
                        (6, diorama_bits_format(diorama_list))
                    }
                    VaultAudioValue::VaultVolumeValue(diorama_value) => {
                        (4, vec![diorama_value.to_bits()])
                    }
                    VaultAudioValue::VaultLevelingValue(diorama_level, diorama_peak) => (
                        5,
                        core::iter::once(diorama_level.to_bits())
                            .chain(diorama_peak.iter().copied().map(f64::to_bits))
                            .collect(),
                    ),
                };
                DioramaSoundData {
                    diorama_stage_activity: diorama_stage.vault_stage_activity,
                    diorama_stage_kind: diorama_kind,
                    diorama_stage_value: diorama_values,
                }
            })
            .collect(),
        diorama_retention_skip: diorama_audio.vault_retention_skip,
        diorama_retention_order: diorama_audio
            .vault_retention_order
            .iter()
            .copied()
            .map(diorama_stage_format)
            .collect(),
    }
}

pub(super) fn diorama_audio_parse(
    diorama_data: DioramaAudioData,
) -> Result<VaultAudioRetention, DioramaStoreRefusal> {
    let diorama_stages = diorama_data
        .diorama_retention_stage
        .into_iter()
        .map(|diorama_stage| {
            let diorama_value = match (
                diorama_stage.diorama_stage_kind,
                diorama_stage.diorama_stage_value.as_slice(),
            ) {
                (0, diorama_list) if diorama_list.len() == 4 => {
                    VaultAudioValue::VaultHighpassValue(diorama_bits_parse(diorama_list)?)
                }
                (1, diorama_list) if diorama_list.len() == 4 => {
                    VaultAudioValue::VaultLowpassValue(diorama_bits_parse(diorama_list)?)
                }
                (2, diorama_list) if diorama_list.len() == 7 => {
                    VaultAudioValue::VaultNoiseValue(diorama_bits_parse(diorama_list)?)
                }
                (6, diorama_list) if diorama_list.len().is_multiple_of(2) => {
                    VaultAudioValue::VaultEqualizerValue(
                        diorama_stage
                            .diorama_stage_value
                            .into_iter()
                            .map(f64::from_bits)
                            .collect(),
                    )
                }
                (4, [diorama_value]) => {
                    VaultAudioValue::VaultVolumeValue(f64::from_bits(*diorama_value))
                }
                (5, [diorama_level, diorama_list @ ..]) if diorama_list.len() == 8 => {
                    VaultAudioValue::VaultLevelingValue(
                        f64::from_bits(*diorama_level),
                        diorama_bits_parse(diorama_list)?,
                    )
                }
                _ => return Err(DioramaStoreRefusal::DioramaCorruptRefusal),
            };
            Ok(VaultAudioStage {
                vault_stage_activity: diorama_stage.diorama_stage_activity,
                vault_stage_value: diorama_value,
            })
        })
        .collect::<Result<Vec<_>, DioramaStoreRefusal>>()?;
    let diorama_order = diorama_data
        .diorama_retention_order
        .into_iter()
        .map(diorama_stage_parse)
        .collect::<Result<Vec<_>, DioramaStoreRefusal>>()?;
    Ok(VaultAudioRetention {
        vault_retention_stage: diorama_stages,
        vault_retention_skip: diorama_data.diorama_retention_skip,
        vault_retention_order: diorama_order,
    })
}

pub(super) fn diorama_detector_format(
    diorama_detector: &DioramaDetectorRetention,
) -> DioramaDetectorData {
    DioramaDetectorData {
        diorama_detector_item: diorama_detector
            .diorama_detector_item
            .iter()
            .map(|diorama_setting| DioramaSettingData {
                diorama_setting_kind: diorama_setting.vault_setting_kind,
                diorama_setting_activation: diorama_setting.vault_setting_activation,
                diorama_setting_mode: diorama_setting.vault_setting_mode,
                diorama_setting_profile: diorama_setting.vault_setting_profile.clone(),
                diorama_setting_minimum: diorama_setting.vault_setting_minimum.to_bits(),
                diorama_setting_coverage: diorama_setting.vault_setting_coverage.to_bits(),
                diorama_setting_tolerance: diorama_setting.vault_setting_tolerance.to_bits(),
                diorama_setting_sensitivity: diorama_setting.vault_setting_sensitivity.to_bits(),
                diorama_setting_threshold: diorama_setting.vault_setting_threshold.to_bits(),
                diorama_setting_interval: diorama_setting.vault_setting_interval.to_bits(),
                diorama_setting_hue: diorama_setting.vault_setting_hue.to_bits(),
                diorama_setting_saturation: diorama_setting.vault_setting_saturation.to_bits(),
                diorama_setting_brightness: diorama_setting.vault_setting_brightness.to_bits(),
            })
            .collect(),
        diorama_detector_flag: diorama_detector.diorama_detector_flag,
    }
}

pub(super) fn diorama_detector_parse(
    diorama_data: DioramaDetectorData,
) -> DioramaDetectorRetention {
    DioramaDetectorRetention {
        diorama_detector_item: diorama_data
            .diorama_detector_item
            .into_iter()
            .map(|diorama_setting| VaultDetectorSetting {
                vault_setting_kind: diorama_setting.diorama_setting_kind,
                vault_setting_activation: diorama_setting.diorama_setting_activation,
                vault_setting_mode: diorama_setting.diorama_setting_mode,
                vault_setting_profile: diorama_setting.diorama_setting_profile,
                vault_setting_minimum: f64::from_bits(diorama_setting.diorama_setting_minimum),
                vault_setting_coverage: f64::from_bits(diorama_setting.diorama_setting_coverage),
                vault_setting_tolerance: f64::from_bits(diorama_setting.diorama_setting_tolerance),
                vault_setting_sensitivity: f64::from_bits(
                    diorama_setting.diorama_setting_sensitivity,
                ),
                vault_setting_threshold: f64::from_bits(diorama_setting.diorama_setting_threshold),
                vault_setting_interval: f64::from_bits(diorama_setting.diorama_setting_interval),
                vault_setting_hue: f64::from_bits(diorama_setting.diorama_setting_hue),
                vault_setting_saturation: f64::from_bits(
                    diorama_setting.diorama_setting_saturation,
                ),
                vault_setting_brightness: f64::from_bits(
                    diorama_setting.diorama_setting_brightness,
                ),
            })
            .collect(),
        diorama_detector_flag: diorama_data.diorama_detector_flag,
    }
}
