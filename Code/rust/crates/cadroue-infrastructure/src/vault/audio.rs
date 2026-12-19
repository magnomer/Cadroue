use alloc::{string::String, vec, vec::Vec};

use cadroue_domain::vault::contract::{
    VaultAudioEntry, VaultAudioPlan, VaultAudioRetention, VaultAudioStage, VaultAudioValue,
    VaultFailure, VaultStageKind,
};

type VaultStageData = (bool, String, Vec<u64>);
type VaultRetentionData = (Vec<VaultStageData>, Option<bool>, Vec<String>);
type VaultAudioData = (
    String,
    u32,
    bool,
    Vec<VaultStageData>,
    Option<VaultRetentionData>,
);

pub(super) fn vault_audio_format(vault_entry: &VaultAudioEntry) -> Result<String, VaultFailure> {
    let vault_plan = &vault_entry.vault_audio_plan;
    let vault_data: VaultAudioData = (
        String::from("Cadroue.Vault.Audio"),
        1,
        vault_plan.vault_audio_skip,
        vault_plan
            .vault_audio_stage
            .iter()
            .map(vault_stage_format)
            .collect(),
        vault_entry
            .vault_audio_retention
            .as_ref()
            .map(|vault_retention| {
                (
                    vault_retention
                        .vault_retention_stage
                        .iter()
                        .map(vault_stage_format)
                        .collect(),
                    vault_retention.vault_retention_skip,
                    vault_retention
                        .vault_retention_order
                        .iter()
                        .map(|vault_kind| vault_kind_format(*vault_kind).into())
                        .collect(),
                )
            }),
    );
    serde_json::to_string(&vault_data).map_err(|_| VaultFailure::VaultInvalidFailure)
}

pub(super) fn vault_audio_parse(vault_bytes: &[u8]) -> Result<VaultAudioEntry, VaultFailure> {
    let (vault_identity, vault_version, vault_skip, vault_stage, vault_retention): VaultAudioData =
        serde_json::from_slice(vault_bytes).map_err(|_| VaultFailure::VaultCorruptFailure)?;
    if vault_identity != "Cadroue.Vault.Audio" || vault_version != 1 {
        return Err(VaultFailure::VaultCorruptFailure);
    }
    Ok(VaultAudioEntry {
        vault_audio_plan: VaultAudioPlan {
            vault_audio_skip: vault_skip,
            vault_audio_stage: vault_stage
                .into_iter()
                .map(vault_stage_parse)
                .collect::<Result<_, _>>()?,
        },
        vault_audio_retention: vault_retention.map(vault_retention_parse).transpose()?,
    })
}

fn vault_retention_parse(
    (vault_stage, vault_skip, vault_order): VaultRetentionData,
) -> Result<VaultAudioRetention, VaultFailure> {
    Ok(VaultAudioRetention {
        vault_retention_stage: vault_stage
            .into_iter()
            .map(vault_stage_parse)
            .collect::<Result<_, _>>()?,
        vault_retention_skip: vault_skip,
        vault_retention_order: vault_order
            .iter()
            .map(|vault_kind| vault_kind_parse(vault_kind))
            .collect::<Result<_, _>>()?,
    })
}

fn vault_kind_format(vault_kind: VaultStageKind) -> &'static str {
    match vault_kind {
        VaultStageKind::VaultStageHighpass => "Highpass",
        VaultStageKind::VaultStageLowpass => "Lowpass",
        VaultStageKind::VaultStageNoise => "Noise",
        VaultStageKind::VaultStageVolume => "Volume",
        VaultStageKind::VaultStageEqualizer => "Equalizer",
        VaultStageKind::VaultStageLeveling => "Leveling",
    }
}

fn vault_kind_parse(vault_kind: &str) -> Result<VaultStageKind, VaultFailure> {
    match vault_kind {
        "Highpass" => Ok(VaultStageKind::VaultStageHighpass),
        "Lowpass" => Ok(VaultStageKind::VaultStageLowpass),
        "Noise" => Ok(VaultStageKind::VaultStageNoise),
        "Volume" => Ok(VaultStageKind::VaultStageVolume),
        "Equalizer" => Ok(VaultStageKind::VaultStageEqualizer),
        "Leveling" => Ok(VaultStageKind::VaultStageLeveling),
        _ => Err(VaultFailure::VaultCorruptFailure),
    }
}

fn vault_bits_format(vault_values: &[f64]) -> Vec<u64> {
    vault_values.iter().copied().map(f64::to_bits).collect()
}

fn vault_bits_parse<const VAULT_COUNT: usize>(
    vault_list: &[u64],
) -> Result<[f64; VAULT_COUNT], VaultFailure> {
    <[u64; VAULT_COUNT]>::try_from(vault_list)
        .map(|vault_bits| vault_bits.map(f64::from_bits))
        .map_err(|_| VaultFailure::VaultCorruptFailure)
}

fn vault_stage_format(vault_stage: &VaultAudioStage) -> VaultStageData {
    let (vault_kind, vault_data) = match &vault_stage.vault_stage_value {
        VaultAudioValue::VaultHighpassValue(vault_value) => (
            VaultStageKind::VaultStageHighpass,
            vault_bits_format(vault_value),
        ),
        VaultAudioValue::VaultLowpassValue(vault_value) => (
            VaultStageKind::VaultStageLowpass,
            vault_bits_format(vault_value),
        ),
        VaultAudioValue::VaultNoiseValue(vault_value) => (
            VaultStageKind::VaultStageNoise,
            vault_bits_format(vault_value),
        ),
        VaultAudioValue::VaultVolumeValue(vault_value) => (
            VaultStageKind::VaultStageVolume,
            vec![vault_value.to_bits()],
        ),
        VaultAudioValue::VaultEqualizerValue(vault_value) => (
            VaultStageKind::VaultStageEqualizer,
            core::iter::once(u64::MAX)
                .chain(vault_value.iter().copied().map(f64::to_bits))
                .collect(),
        ),
        VaultAudioValue::VaultLevelingValue(vault_level, vault_peak) => (
            VaultStageKind::VaultStageLeveling,
            core::iter::once(vault_level.to_bits())
                .chain(vault_peak.iter().copied().map(f64::to_bits))
                .collect(),
        ),
    };
    (
        vault_stage.vault_stage_activity,
        vault_kind_format(vault_kind).into(),
        vault_data,
    )
}

fn vault_stage_parse(
    (vault_activity, vault_kind, vault_data): VaultStageData,
) -> Result<VaultAudioStage, VaultFailure> {
    let vault_value = match (vault_kind_parse(&vault_kind)?, vault_data.as_slice()) {
        (VaultStageKind::VaultStageHighpass, vault_list) if vault_list.len() == 4 => {
            VaultAudioValue::VaultHighpassValue(vault_bits_parse(vault_list)?)
        }
        (VaultStageKind::VaultStageLowpass, vault_list) if vault_list.len() == 4 => {
            VaultAudioValue::VaultLowpassValue(vault_bits_parse(vault_list)?)
        }
        (VaultStageKind::VaultStageNoise, vault_list) if vault_list.len() == 7 => {
            VaultAudioValue::VaultNoiseValue(vault_bits_parse(vault_list)?)
        }
        (VaultStageKind::VaultStageVolume, [vault_value]) => {
            VaultAudioValue::VaultVolumeValue(f64::from_bits(*vault_value))
        }
        (VaultStageKind::VaultStageEqualizer, [u64::MAX, vault_list @ ..])
            if vault_list.len().is_multiple_of(2) =>
        {
            VaultAudioValue::VaultEqualizerValue(
                vault_list.iter().copied().map(f64::from_bits).collect(),
            )
        }
        (VaultStageKind::VaultStageLeveling, [vault_level, vault_list @ ..])
            if vault_list.len() == 8 =>
        {
            VaultAudioValue::VaultLevelingValue(
                f64::from_bits(*vault_level),
                vault_bits_parse(vault_list)?,
            )
        }
        _ => return Err(VaultFailure::VaultCorruptFailure),
    };
    Ok(VaultAudioStage {
        vault_stage_activity: vault_activity,
        vault_stage_value: vault_value,
    })
}
