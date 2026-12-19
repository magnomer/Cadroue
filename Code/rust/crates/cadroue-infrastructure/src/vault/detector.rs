use alloc::{string::String, vec::Vec};

use cadroue_domain::vault::contract::{VaultDetectorEntry, VaultDetectorSetting, VaultFailure};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct VaultSettingData {
    vault_setting_kind: i32,
    vault_setting_activation: bool,
    vault_setting_mode: i32,
    vault_setting_profile: String,
    vault_setting_minimum: u64,
    vault_setting_coverage: u64,
    vault_setting_tolerance: u64,
    vault_setting_sensitivity: u64,
    vault_setting_threshold: u64,
    vault_setting_interval: u64,
    vault_setting_hue: u64,
    vault_setting_saturation: u64,
    vault_setting_brightness: u64,
}

#[derive(Serialize, Deserialize)]
struct VaultDetectorData {
    vault_detector_tag: String,
    vault_detector_revision: u32,
    vault_detector_item: Vec<VaultSettingData>,
}

pub(super) fn vault_detector_format(
    vault_entry: &VaultDetectorEntry,
) -> Result<String, VaultFailure> {
    let vault_data = VaultDetectorData {
        vault_detector_tag: String::from("Cadroue.Vault.Detector"),
        vault_detector_revision: 1,
        vault_detector_item: vault_entry
            .vault_detector_item
            .iter()
            .map(|vault_setting| VaultSettingData {
                vault_setting_kind: vault_setting.vault_setting_kind,
                vault_setting_activation: vault_setting.vault_setting_activation,
                vault_setting_mode: vault_setting.vault_setting_mode,
                vault_setting_profile: vault_setting.vault_setting_profile.clone(),
                vault_setting_minimum: vault_setting.vault_setting_minimum.to_bits(),
                vault_setting_coverage: vault_setting.vault_setting_coverage.to_bits(),
                vault_setting_tolerance: vault_setting.vault_setting_tolerance.to_bits(),
                vault_setting_sensitivity: vault_setting.vault_setting_sensitivity.to_bits(),
                vault_setting_threshold: vault_setting.vault_setting_threshold.to_bits(),
                vault_setting_interval: vault_setting.vault_setting_interval.to_bits(),
                vault_setting_hue: vault_setting.vault_setting_hue.to_bits(),
                vault_setting_saturation: vault_setting.vault_setting_saturation.to_bits(),
                vault_setting_brightness: vault_setting.vault_setting_brightness.to_bits(),
            })
            .collect(),
    };
    serde_json::to_string(&vault_data).map_err(|_| VaultFailure::VaultInvalidFailure)
}

pub(super) fn vault_detector_parse(vault_bytes: &[u8]) -> Result<VaultDetectorEntry, VaultFailure> {
    let vault_data: VaultDetectorData =
        serde_json::from_slice(vault_bytes).map_err(|_| VaultFailure::VaultCorruptFailure)?;
    if vault_data.vault_detector_tag != "Cadroue.Vault.Detector"
        || vault_data.vault_detector_revision != 1
    {
        return Err(VaultFailure::VaultCorruptFailure);
    }
    Ok(VaultDetectorEntry {
        vault_detector_item: vault_data
            .vault_detector_item
            .into_iter()
            .map(|vault_setting| VaultDetectorSetting {
                vault_setting_kind: vault_setting.vault_setting_kind,
                vault_setting_activation: vault_setting.vault_setting_activation,
                vault_setting_mode: vault_setting.vault_setting_mode,
                vault_setting_profile: vault_setting.vault_setting_profile,
                vault_setting_minimum: f64::from_bits(vault_setting.vault_setting_minimum),
                vault_setting_coverage: f64::from_bits(vault_setting.vault_setting_coverage),
                vault_setting_tolerance: f64::from_bits(vault_setting.vault_setting_tolerance),
                vault_setting_sensitivity: f64::from_bits(vault_setting.vault_setting_sensitivity),
                vault_setting_threshold: f64::from_bits(vault_setting.vault_setting_threshold),
                vault_setting_interval: f64::from_bits(vault_setting.vault_setting_interval),
                vault_setting_hue: f64::from_bits(vault_setting.vault_setting_hue),
                vault_setting_saturation: f64::from_bits(vault_setting.vault_setting_saturation),
                vault_setting_brightness: f64::from_bits(vault_setting.vault_setting_brightness),
            })
            .collect(),
    })
}
