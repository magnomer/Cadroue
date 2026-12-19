use alloc::vec::Vec;

use cadroue_application::cache::contract::{
    CacheDefectKind, CachePlan, CacheSalvageBasis, CacheSalvageForm,
};
use cadroue_application::vault::contract::{
    VaultAudioEntry, VaultAudioPlan, VaultAudioStage, VaultAudioValue, VaultBalance,
    VaultBalanceMethod, VaultColor, VaultColorStage, VaultCurvePoint, VaultEditEntry,
    VaultRotation,
};
use cadroue_application::wharf::contract::{
    WharfAudioIntent, WharfAudioOutput, WharfAudioStage, WharfBalanceMethod, WharfColorIntent,
    WharfColorOutput, WharfColorStage, WharfCrop, WharfEdges, WharfEncoding, WharfEncodingAudio,
    WharfEncodingStream, WharfEncodingVideo, WharfFixIntent, WharfFixKind, WharfFlip,
    WharfFolderSelection, WharfOperation, WharfPoint, WharfProfile, WharfRotation, WharfSalvage,
    WharfSalvageBasis, WharfSalvageMode,
};

use crate::formulary::contract::{FormularyEntry, FormularyStream};
use crate::itinerary::contract::ItineraryAudioRetention;

use super::intent::{
    SortieIntent, sortie_bands_build, sortie_filter_build, sortie_leveling_build,
    sortie_noise_build, sortie_retention_convert,
};

pub(super) fn sortie_plan_convert(sortie_plan: Option<CachePlan>) -> SortieIntent {
    let mut sortie_intent = SortieIntent::default();
    let Some(sortie_plan) = sortie_plan else {
        return sortie_intent;
    };
    sortie_intent.sortie_intent_fix = WharfFixIntent {
        wharf_fix_operations: sortie_plan
            .cache_plan_entry
            .iter()
            .map(|sortie_entry| WharfOperation {
                wharf_operation_kind: sortie_defect_convert(sortie_entry.cache_plan_kind),
                wharf_operation_repair: sortie_entry.cache_plan_repair,
                wharf_operation_persistence: sortie_entry.cache_plan_persistence,
            })
            .collect(),
        wharf_fix_salvage: WharfSalvage {
            wharf_salvage_activity: sortie_plan.cache_plan_salvage.cache_plan_activity,
            wharf_salvage_mode: match sortie_plan.cache_plan_salvage.cache_plan_form {
                CacheSalvageForm::CacheSalvageReunion => WharfSalvageMode::WharfSalvageReassembly,
                CacheSalvageForm::CacheSalvageSeparation => {
                    WharfSalvageMode::WharfSalvageSeparation
                }
            },
            wharf_salvage_basis: match sortie_plan.cache_plan_salvage.cache_plan_basis {
                CacheSalvageBasis::CacheSalvageSource => WharfSalvageBasis::WharfSalvageOrigin,
                CacheSalvageBasis::CacheRepairedBasis => WharfSalvageBasis::WharfRepairedBasis,
            },
            wharf_salvage_persistence: sortie_plan.cache_plan_salvage.cache_plan_persistence,
        },
    };
    sortie_intent
}

pub(super) fn sortie_edit_convert(sortie_edit: Option<VaultEditEntry>) -> SortieIntent {
    let mut sortie_intent = SortieIntent::default();
    let Some(sortie_edit) = sortie_edit else {
        return sortie_intent;
    };
    if sortie_edit.vault_edit_omission == Some(true) {
        return sortie_intent;
    }
    sortie_intent.sortie_intent_crop = sortie_edit
        .vault_edit_crop
        .filter(|sortie_plan| sortie_plan.vault_crop_activation)
        .map(|sortie_plan| WharfCrop {
            wharf_crop_edges: WharfEdges {
                wharf_left_edge: sortie_plan.vault_left_edge,
                wharf_top_edge: sortie_plan.vault_top_edge,
                wharf_right_edge: sortie_plan.vault_right_edge,
                wharf_bottom_edge: sortie_plan.vault_bottom_edge,
            },
            wharf_crop_rotation: match sortie_plan.vault_crop_rotation {
                VaultRotation::VaultRotationAbsence => WharfRotation::WharfRotationAbsence,
                VaultRotation::VaultClockwiseRotation => WharfRotation::WharfClockwiseRotation,
                VaultRotation::VaultRotationHalf => WharfRotation::WharfRotationHalf,
                VaultRotation::VaultCounterclockwiseRotation => {
                    WharfRotation::WharfCounterclockwiseRotation
                }
            },
            wharf_crop_flip: WharfFlip {
                wharf_horizontal_flip: sortie_plan.vault_horizontal_flip,
                wharf_vertical_flip: sortie_plan.vault_vertical_flip,
            },
        })
        .unwrap_or_default();
    sortie_intent.sortie_intent_color = sortie_color_read(
        sortie_edit.vault_edit_balance,
        sortie_edit.vault_edit_color.as_ref(),
    );
    sortie_intent
}

pub(super) fn sortie_record_convert(
    sortie_entry: Option<VaultAudioEntry>,
    sortie_retention: Option<&ItineraryAudioRetention>,
) -> SortieIntent {
    let mut sortie_intent = SortieIntent::default();
    if let Some(sortie_entry) = sortie_entry {
        sortie_intent.sortie_intent_audio = sortie_audio_read(&sortie_entry.vault_audio_plan);
    } else if let Some(sortie_retention) = sortie_retention {
        sortie_intent.sortie_intent_audio = sortie_retention_convert(sortie_retention);
    }
    sortie_intent
}

fn sortie_audio_read(sortie_plan: &VaultAudioPlan) -> WharfAudioIntent {
    WharfAudioIntent {
        wharf_audio_steps: sortie_plan
            .vault_audio_stage
            .iter()
            .map(sortie_stage_read)
            .collect(),
        wharf_audio_skip: sortie_plan.vault_audio_skip,
    }
}

fn sortie_stage_read(sortie_stage: &VaultAudioStage) -> WharfAudioOutput {
    let wharf_audio_stage = match &sortie_stage.vault_stage_value {
        VaultAudioValue::VaultHighpassValue(sortie_frequency) => {
            WharfAudioStage::WharfStageHighpass(sortie_filter_build(sortie_frequency))
        }
        VaultAudioValue::VaultLowpassValue(sortie_frequency) => {
            WharfAudioStage::WharfStageLowpass(sortie_filter_build(sortie_frequency))
        }
        VaultAudioValue::VaultNoiseValue(sortie_reduction) => sortie_noise_build(sortie_reduction),
        VaultAudioValue::VaultEqualizerValue(sortie_gains) => {
            WharfAudioStage::WharfStageEqualizer {
                wharf_audio_bands: sortie_bands_build(sortie_gains),
            }
        }
        VaultAudioValue::VaultVolumeValue(sortie_gain) => WharfAudioStage::WharfStageVolume {
            wharf_audio_gain: *sortie_gain,
        },
        VaultAudioValue::VaultLevelingValue(sortie_target, sortie_peak) => {
            sortie_leveling_build(*sortie_target, sortie_peak)
        }
    };
    WharfAudioOutput {
        wharf_audio_activity: sortie_stage.vault_stage_activity,
        wharf_audio_stage,
    }
}

fn sortie_color_read(
    sortie_balance: Option<VaultBalance>,
    sortie_color: Option<&VaultColor>,
) -> WharfColorIntent {
    let Some(sortie_color) = sortie_color else {
        return WharfColorIntent {
            wharf_color_steps: sortie_balance
                .into_iter()
                .map(sortie_balance_read)
                .collect(),
        };
    };
    let mut sortie_steps = Vec::with_capacity(sortie_color.vault_color_order.len());
    for sortie_stage in &sortie_color.vault_color_order {
        let (wharf_output_activity, wharf_output_stage) = match sortie_stage {
            VaultColorStage::VaultColorBalance => {
                if let Some(sortie_balance) = sortie_balance {
                    sortie_steps.push(sortie_balance_read(sortie_balance));
                }
                continue;
            }
            VaultColorStage::VaultColorExposure => (
                sortie_color.vault_color_exposure.vault_exposure_activity,
                WharfColorStage::WharfStageExposure {
                    wharf_stage_value: sortie_color.vault_color_exposure.vault_exposure_value,
                },
            ),
            VaultColorStage::VaultColorBrightness => (
                sortie_color.vault_color_brightness.vault_tone_activity,
                WharfColorStage::WharfStageBrightness {
                    wharf_stage_value: sortie_color.vault_color_brightness.vault_tone_value,
                },
            ),
            VaultColorStage::VaultColorContrast => (
                sortie_color.vault_color_contrast.vault_tone_activity,
                WharfColorStage::WharfStageContrast {
                    wharf_stage_value: sortie_color.vault_color_contrast.vault_tone_value,
                },
            ),
            VaultColorStage::VaultColorGamma => (
                sortie_color.vault_color_gamma.vault_gamma_activity,
                WharfColorStage::WharfStageGamma {
                    wharf_stage_gamma: sortie_color.vault_color_gamma.vault_gamma_master,
                    wharf_stage_red: sortie_color.vault_color_gamma.vault_gamma_red,
                    wharf_stage_green: sortie_color.vault_color_gamma.vault_gamma_green,
                    wharf_stage_blue: sortie_color.vault_color_gamma.vault_gamma_blue,
                    wharf_stage_highlight: sortie_color.vault_color_gamma.vault_gamma_highlight,
                },
            ),
            VaultColorStage::VaultColorSaturation => (
                sortie_color.vault_color_saturation.vault_tone_activity,
                WharfColorStage::WharfStageSaturation {
                    wharf_stage_value: sortie_color.vault_color_saturation.vault_tone_value,
                },
            ),
            VaultColorStage::VaultColorCurve => (
                sortie_color.vault_color_curve.vault_curve_activity,
                WharfColorStage::WharfStageCurve {
                    wharf_stage_master: sortie_curve_read(
                        &sortie_color.vault_color_curve.vault_curve_master,
                    ),
                    wharf_stage_red: sortie_curve_read(
                        &sortie_color.vault_color_curve.vault_curve_red,
                    ),
                    wharf_stage_green: sortie_curve_read(
                        &sortie_color.vault_color_curve.vault_curve_green,
                    ),
                    wharf_stage_blue: sortie_curve_read(
                        &sortie_color.vault_color_curve.vault_curve_blue,
                    ),
                },
            ),
        };
        sortie_steps.push(WharfColorOutput {
            wharf_output_activity,
            wharf_output_stage,
        });
    }
    WharfColorIntent {
        wharf_color_steps: sortie_steps,
    }
}

fn sortie_balance_read(sortie_balance: VaultBalance) -> WharfColorOutput {
    let [wharf_stage_red, wharf_stage_green, wharf_stage_blue] = sortie_balance.vault_balance_gain;
    let wharf_output_stage = match sortie_balance.vault_balance_method {
        VaultBalanceMethod::VaultBalanceManual => WharfColorStage::WharfStageManual {
            wharf_stage_saturation: sortie_balance.vault_balance_saturation,
            wharf_stage_red,
            wharf_stage_green,
            wharf_stage_blue,
        },
        sortie_method => WharfColorStage::WharfStageBalance {
            wharf_stage_method: match sortie_method {
                VaultBalanceMethod::VaultBalanceExtremum => WharfBalanceMethod::WharfMethodExtremum,
                VaultBalanceMethod::VaultBalanceMedian => WharfBalanceMethod::WharfMethodMedian,
                _ => WharfBalanceMethod::WharfMethodAverage,
            },
            wharf_stage_saturation: sortie_balance.vault_balance_saturation,
        },
    };
    WharfColorOutput {
        wharf_output_activity: sortie_balance.vault_balance_activity,
        wharf_output_stage,
    }
}

fn sortie_curve_read(sortie_points: &[VaultCurvePoint]) -> Vec<WharfPoint> {
    sortie_points
        .iter()
        .map(|sortie_point| WharfPoint {
            wharf_point_input: sortie_point.vault_point_input,
            wharf_point_output: sortie_point.vault_point_output,
        })
        .collect()
}

fn sortie_defect_convert(sortie_kind: CacheDefectKind) -> WharfFixKind {
    match sortie_kind {
        CacheDefectKind::CacheDefectContainer => WharfFixKind::WharfKindContainer,
        CacheDefectKind::CacheDefectTruncation => WharfFixKind::WharfKindTruncation,
        CacheDefectKind::CacheDefectTransport => WharfFixKind::WharfKindTransport,
        CacheDefectKind::CacheDefectMetadata => WharfFixKind::WharfKindMetadata,
        CacheDefectKind::CacheDefectIndex => WharfFixKind::WharfKindIndex,
        CacheDefectKind::CacheDefectFraming => WharfFixKind::WharfKindFraming,
        CacheDefectKind::CacheDefectConfiguration => WharfFixKind::WharfKindConfiguration,
        CacheDefectKind::CacheDefectTiming => WharfFixKind::WharfKindTiming,
        CacheDefectKind::CacheSecondaryDefect => WharfFixKind::WharfSecondaryFault,
        CacheDefectKind::CacheSliceDefect => WharfFixKind::WharfSliceFault,
        CacheDefectKind::CacheCodedDefect => WharfFixKind::WharfCodedFault,
    }
}

pub(super) fn sortie_profile_convert(sortie_entry: &FormularyEntry) -> WharfProfile {
    let sortie_content = &sortie_entry.formulary_entry_content;
    let sortie_encoding = &sortie_content.formulary_entry_encoding;
    let sortie_video = &sortie_encoding.formulary_encoding_video;
    let sortie_audio = &sortie_encoding.formulary_encoding_audio;
    let sortie_folder = &sortie_content.formulary_entry_folder;
    WharfProfile {
        wharf_profile_name: sortie_entry.formulary_entry_name.clone(),
        wharf_profile_encoding: WharfEncoding {
            wharf_encoding_pattern: sortie_encoding.formulary_encoding_pattern.clone(),
            wharf_encoding_container: sortie_encoding.formulary_encoding_container.clone(),
            wharf_encoding_extension: sortie_encoding.formulary_encoding_extension.clone(),
            wharf_encoding_location: sortie_encoding.formulary_encoding_location.clone(),
            wharf_encoding_folder: sortie_encoding.formulary_encoding_folder.clone(),
            wharf_encoding_video: WharfEncodingVideo {
                wharf_video_stream: sortie_stream_convert(&sortie_video.formulary_video_stream),
                wharf_video_size: sortie_video.formulary_video_size.clone(),
                wharf_reactive_sizing: sortie_video.formulary_video_reactivity,
                wharf_video_fps: sortie_video.formulary_video_framerate.clone(),
                wharf_video_pixel: sortie_video.formulary_video_pixel.clone(),
            },
            wharf_encoding_audio: WharfEncodingAudio {
                wharf_audio_stream: sortie_stream_convert(&sortie_audio.formulary_audio_stream),
                wharf_audio_sample: sortie_audio.formulary_audio_sample.clone(),
                wharf_audio_channels: sortie_audio.formulary_audio_channel.clone(),
            },
            wharf_encoding_profile: sortie_encoding.formulary_encoding_profile.clone(),
            wharf_encoding_collision: sortie_encoding.formulary_encoding_collision.clone(),
            wharf_encoding_suffix: sortie_encoding.formulary_encoding_suffix.clone(),
        },
        wharf_profile_folders: WharfFolderSelection {
            wharf_folder_subfolder: sortie_folder.formulary_folder_subfolder.clone(),
            wharf_folder_sibling: sortie_folder.formulary_folder_sibling.clone(),
            wharf_folder_custom: sortie_folder.formulary_folder_custom.clone(),
        },
        wharf_output_suffix: sortie_content.formulary_output_suffix.clone(),
        wharf_source_suffix: sortie_content.formulary_source_suffix.clone(),
    }
}

fn sortie_stream_convert(sortie_stream: &FormularyStream) -> WharfEncodingStream {
    WharfEncodingStream {
        wharf_stream_selection: sortie_stream.formulary_stream_selection.clone(),
        wharf_stream_mode: sortie_stream.formulary_stream_mode.clone(),
        wharf_stream_encoder: sortie_stream.formulary_stream_encoder.clone(),
        wharf_stream_rate: sortie_stream.formulary_stream_rate.clone(),
        wharf_stream_quality: sortie_stream.formulary_stream_quality.clone(),
        wharf_stream_speed: sortie_stream.formulary_stream_speed.clone(),
        wharf_stream_extras: sortie_stream.formulary_stream_option.clone(),
    }
}
