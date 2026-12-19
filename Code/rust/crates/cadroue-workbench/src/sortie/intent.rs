use alloc::vec::Vec;

use cadroue_application::wharf::contract::{
    WharfAudioIntent, WharfAudioOutput, WharfAudioStage, WharfBalanceMethod, WharfBand,
    WharfColorIntent, WharfColorOutput, WharfColorStage, WharfCrop, WharfEdges, WharfFilterSetting,
    WharfFixIntent, WharfFixKind, WharfFlip, WharfGrain, WharfLeveling, WharfOperation, WharfPoint,
    WharfRotation, WharfSalvage, WharfSalvageBasis, WharfSalvageMode,
};

use crate::itinerary::contract::{
    ItineraryAudioPlan, ItineraryAudioRetention, ItineraryAudioStage, ItineraryAudioValue,
};
use crate::regimen::contract::{
    FramerIntent, FramerRotation, RegimenBalance, RegimenBalanceMethod, RegimenDraft, RegimenPoint,
};
use crate::salve::contract::{SalveBasis, SalveForm, SalveKind, SalvePlan};

#[derive(Clone, Debug, Default)]
pub(super) struct SortieIntent {
    pub(super) sortie_intent_crop: WharfCrop,
    pub(super) sortie_intent_color: WharfColorIntent,
    pub(super) sortie_intent_audio: WharfAudioIntent,
    pub(super) sortie_intent_fix: WharfFixIntent,
}

pub(super) fn sortie_crop_convert(sortie_crop: Option<FramerIntent>) -> WharfCrop {
    let Some(sortie_crop) = sortie_crop else {
        return WharfCrop::default();
    };
    WharfCrop {
        wharf_crop_edges: WharfEdges {
            wharf_left_edge: sortie_crop.framer_intent_edges.framer_left_edge,
            wharf_top_edge: sortie_crop.framer_intent_edges.framer_top_edge,
            wharf_right_edge: sortie_crop.framer_intent_edges.framer_right_edge,
            wharf_bottom_edge: sortie_crop.framer_intent_edges.framer_bottom_edge,
        },
        wharf_crop_rotation: match sortie_crop.framer_intent_rotation {
            FramerRotation::FramerRotationAbsence => WharfRotation::WharfRotationAbsence,
            FramerRotation::FramerClockwiseRotation => WharfRotation::WharfClockwiseRotation,
            FramerRotation::FramerRotationHalf => WharfRotation::WharfRotationHalf,
            FramerRotation::FramerCounterclockwiseRotation => {
                WharfRotation::WharfCounterclockwiseRotation
            }
        },
        wharf_crop_flip: WharfFlip {
            wharf_horizontal_flip: sortie_crop.framer_intent_flip.framer_horizontal_flip,
            wharf_vertical_flip: sortie_crop.framer_intent_flip.framer_vertical_flip,
        },
    }
}

pub(super) fn sortie_color_convert(
    sortie_balance: Option<RegimenBalance>,
    sortie_color: &[RegimenDraft],
) -> WharfColorIntent {
    let mut sortie_steps = Vec::with_capacity(sortie_color.len() + 1);
    let mut sortie_balance_flag = false;
    for sortie_draft in sortie_color {
        if matches!(sortie_draft, RegimenDraft::RegimenDraftBalance(_)) {
            sortie_balance_flag = true;
        }
        sortie_steps.push(sortie_draft_convert(sortie_draft));
    }
    if !sortie_balance_flag && let Some(sortie_balance) = sortie_balance {
        sortie_steps.insert(0, sortie_balance_convert(sortie_balance));
    }
    WharfColorIntent {
        wharf_color_steps: sortie_steps,
    }
}

fn sortie_balance_convert(sortie_balance: RegimenBalance) -> WharfColorOutput {
    let [wharf_stage_red, wharf_stage_green, wharf_stage_blue] =
        sortie_balance.regimen_balance_gain;
    let wharf_output_stage = match sortie_balance.regimen_balance_method {
        RegimenBalanceMethod::RegimenBalanceManual => WharfColorStage::WharfStageManual {
            wharf_stage_saturation: sortie_balance.regimen_balance_saturation,
            wharf_stage_red,
            wharf_stage_green,
            wharf_stage_blue,
        },
        sortie_method => WharfColorStage::WharfStageBalance {
            wharf_stage_method: match sortie_method {
                RegimenBalanceMethod::RegimenBalanceExtremum => {
                    WharfBalanceMethod::WharfMethodExtremum
                }
                RegimenBalanceMethod::RegimenBalanceMedian => WharfBalanceMethod::WharfMethodMedian,
                _ => WharfBalanceMethod::WharfMethodAverage,
            },
            wharf_stage_saturation: sortie_balance.regimen_balance_saturation,
        },
    };
    WharfColorOutput {
        wharf_output_activity: sortie_balance.regimen_balance_activity,
        wharf_output_stage,
    }
}

fn sortie_draft_convert(sortie_draft: &RegimenDraft) -> WharfColorOutput {
    let (wharf_output_activity, wharf_output_stage) = match sortie_draft {
        RegimenDraft::RegimenDraftBalance(sortie_balance) => {
            return sortie_balance_convert(*sortie_balance);
        }
        RegimenDraft::RegimenDraftExposure {
            regimen_draft_activity,
            regimen_draft_value,
        } => (
            *regimen_draft_activity,
            WharfColorStage::WharfStageExposure {
                wharf_stage_value: *regimen_draft_value,
            },
        ),
        RegimenDraft::RegimenDraftBrightness {
            regimen_draft_activity,
            regimen_draft_value,
        } => (
            *regimen_draft_activity,
            WharfColorStage::WharfStageBrightness {
                wharf_stage_value: *regimen_draft_value,
            },
        ),
        RegimenDraft::RegimenDraftContrast {
            regimen_draft_activity,
            regimen_draft_value,
        } => (
            *regimen_draft_activity,
            WharfColorStage::WharfStageContrast {
                wharf_stage_value: *regimen_draft_value,
            },
        ),
        RegimenDraft::RegimenDraftSaturation {
            regimen_draft_activity,
            regimen_draft_value,
        } => (
            *regimen_draft_activity,
            WharfColorStage::WharfStageSaturation {
                wharf_stage_value: *regimen_draft_value,
            },
        ),
        RegimenDraft::RegimenDraftGamma {
            regimen_draft_activity,
            regimen_draft_values:
                [
                    wharf_stage_gamma,
                    wharf_stage_red,
                    wharf_stage_green,
                    wharf_stage_blue,
                    wharf_stage_highlight,
                ],
        } => (
            *regimen_draft_activity,
            WharfColorStage::WharfStageGamma {
                wharf_stage_gamma: *wharf_stage_gamma,
                wharf_stage_red: *wharf_stage_red,
                wharf_stage_green: *wharf_stage_green,
                wharf_stage_blue: *wharf_stage_blue,
                wharf_stage_highlight: *wharf_stage_highlight,
            },
        ),
        RegimenDraft::RegimenDraftCurve {
            regimen_draft_activity,
            regimen_draft_curve,
        } => (
            *regimen_draft_activity,
            WharfColorStage::WharfStageCurve {
                wharf_stage_master: sortie_curve_convert(&regimen_draft_curve.regimen_curve_master),
                wharf_stage_red: sortie_curve_convert(&regimen_draft_curve.regimen_curve_red),
                wharf_stage_green: sortie_curve_convert(&regimen_draft_curve.regimen_curve_green),
                wharf_stage_blue: sortie_curve_convert(&regimen_draft_curve.regimen_curve_blue),
            },
        ),
    };
    WharfColorOutput {
        wharf_output_activity,
        wharf_output_stage,
    }
}

fn sortie_curve_convert(sortie_points: &[RegimenPoint]) -> Vec<WharfPoint> {
    sortie_points
        .iter()
        .map(|sortie_point| WharfPoint {
            wharf_point_input: sortie_point.regimen_point_input,
            wharf_point_output: sortie_point.regimen_point_output,
        })
        .collect()
}

pub(super) fn sortie_audio_convert(sortie_audio: Option<&ItineraryAudioPlan>) -> WharfAudioIntent {
    let Some(sortie_audio) = sortie_audio else {
        return WharfAudioIntent::default();
    };
    WharfAudioIntent {
        wharf_audio_steps: sortie_audio
            .itinerary_audio_stage
            .iter()
            .map(sortie_stage_convert)
            .collect(),
        wharf_audio_skip: sortie_audio.itinerary_audio_skip,
    }
}

pub(super) fn sortie_retention_convert(
    sortie_retention: &ItineraryAudioRetention,
) -> WharfAudioIntent {
    WharfAudioIntent {
        wharf_audio_steps: sortie_retention
            .itinerary_retention_stage
            .iter()
            .map(sortie_stage_convert)
            .collect(),
        wharf_audio_skip: sortie_retention.itinerary_retention_skip.unwrap_or(false),
    }
}

fn sortie_stage_convert(sortie_stage: &ItineraryAudioStage) -> WharfAudioOutput {
    let wharf_audio_stage = match &sortie_stage.itinerary_stage_value {
        ItineraryAudioValue::ItineraryHighpassValue(sortie_frequency) => {
            WharfAudioStage::WharfStageHighpass(sortie_filter_build(sortie_frequency))
        }
        ItineraryAudioValue::ItineraryLowpassValue(sortie_frequency) => {
            WharfAudioStage::WharfStageLowpass(sortie_filter_build(sortie_frequency))
        }
        ItineraryAudioValue::ItineraryNoiseValue(sortie_reduction) => {
            sortie_noise_build(sortie_reduction)
        }
        ItineraryAudioValue::ItineraryEqualizerValue(sortie_gains) => {
            WharfAudioStage::WharfStageEqualizer {
                wharf_audio_bands: sortie_bands_build(sortie_gains),
            }
        }
        ItineraryAudioValue::ItineraryVolumeValue(sortie_gain) => {
            WharfAudioStage::WharfStageVolume {
                wharf_audio_gain: *sortie_gain,
            }
        }
        ItineraryAudioValue::ItineraryLevelingValue(sortie_target, sortie_peak) => {
            sortie_leveling_build(*sortie_target, sortie_peak)
        }
    };
    WharfAudioOutput {
        wharf_audio_activity: sortie_stage.itinerary_stage_activity,
        wharf_audio_stage,
    }
}

pub(super) fn sortie_bands_build(sortie_gains: &[f64]) -> Vec<WharfBand> {
    sortie_gains
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[wharf_band_frequency, wharf_band_gain]| WharfBand {
            wharf_band_frequency,
            wharf_band_gain,
        })
        .collect()
}

pub(super) fn sortie_fix_convert(sortie_fix: Option<&SalvePlan>) -> WharfFixIntent {
    let Some(sortie_fix) = sortie_fix else {
        return WharfFixIntent::default();
    };
    WharfFixIntent {
        wharf_fix_operations: sortie_fix
            .salve_plan_entries
            .iter()
            .map(|sortie_entry| WharfOperation {
                wharf_operation_kind: sortie_kind_convert(sortie_entry.salve_plan_kind),
                wharf_operation_repair: sortie_entry.salve_plan_repair,
                wharf_operation_persistence: sortie_entry.salve_plan_persistence,
            })
            .collect(),
        wharf_fix_salvage: WharfSalvage {
            wharf_salvage_activity: sortie_fix.salve_plan_salvage.salve_plan_activity,
            wharf_salvage_mode: match sortie_fix.salve_plan_salvage.salve_plan_form {
                SalveForm::SalveFormReunion => WharfSalvageMode::WharfSalvageReassembly,
                SalveForm::SalveFormSeparation => WharfSalvageMode::WharfSalvageSeparation,
            },
            wharf_salvage_basis: match sortie_fix.salve_plan_salvage.salve_plan_basis {
                SalveBasis::SalveBasisSource => WharfSalvageBasis::WharfSalvageOrigin,
                SalveBasis::SalveRepairedBasis => WharfSalvageBasis::WharfRepairedBasis,
            },
            wharf_salvage_persistence: sortie_fix.salve_plan_salvage.salve_plan_persistence,
        },
    }
}

fn sortie_kind_convert(sortie_kind: SalveKind) -> WharfFixKind {
    match sortie_kind {
        SalveKind::SalveKindContainer => WharfFixKind::WharfKindContainer,
        SalveKind::SalveKindTruncation => WharfFixKind::WharfKindTruncation,
        SalveKind::SalveKindTransport => WharfFixKind::WharfKindTransport,
        SalveKind::SalveKindMetadata => WharfFixKind::WharfKindMetadata,
        SalveKind::SalveKindIndex => WharfFixKind::WharfKindIndex,
        SalveKind::SalveKindFraming => WharfFixKind::WharfKindFraming,
        SalveKind::SalveKindConfiguration => WharfFixKind::WharfKindConfiguration,
        SalveKind::SalveKindTiming => WharfFixKind::WharfKindTiming,
        SalveKind::SalveSecondaryKind => WharfFixKind::WharfSecondaryFault,
        SalveKind::SalveSliceKind => WharfFixKind::WharfSliceFault,
        SalveKind::SalveCodedKind => WharfFixKind::WharfCodedFault,
    }
}

pub(super) fn sortie_filter_build(sortie_setting: &[f64; 4]) -> WharfFilterSetting {
    let [
        wharf_filter_frequency,
        sortie_stage_count,
        sortie_pole_count,
        wharf_filter_resonance,
    ] = *sortie_setting;
    WharfFilterSetting {
        wharf_filter_frequency,
        wharf_filter_stages: sortie_stage_count as u8,
        wharf_filter_poles: sortie_pole_count as u8,
        wharf_filter_resonance,
    }
}

pub(super) fn sortie_noise_build(sortie_setting: &[f64; 7]) -> WharfAudioStage {
    let [
        wharf_audio_reduction,
        wharf_audio_threshold,
        sortie_track,
        sortie_grain,
        wharf_audio_smoothness,
        wharf_audio_adaptivity,
        wharf_audio_residual,
    ] = *sortie_setting;
    WharfAudioStage::WharfStageNoise {
        wharf_audio_reduction,
        wharf_audio_threshold,
        wharf_audio_track: sortie_track != 0.0,
        wharf_audio_grain: match sortie_grain {
            1.0 => WharfGrain::WharfGrainVinyl,
            2.0 => WharfGrain::WharfGrainShellac,
            _ => WharfGrain::WharfGrainWhite,
        },
        wharf_audio_smoothness,
        wharf_audio_adaptivity,
        wharf_audio_residual,
    }
}

pub(super) fn sortie_leveling_build(
    wharf_leveling_target: f64,
    sortie_setting: &[f64; 8],
) -> WharfAudioStage {
    let [
        wharf_leveling_peak,
        wharf_leveling_range,
        sortie_mode,
        sortie_dual_flag,
        wharf_leveling_frame,
        wharf_leveling_gauss,
        wharf_leveling_gain,
        wharf_leveling_compress,
    ] = *sortie_setting;
    let sortie_leveling = WharfLeveling {
        wharf_leveling_target,
        wharf_leveling_peak,
        wharf_leveling_range,
        wharf_dual_switch: sortie_dual_flag != 0.0,
        wharf_leveling_frame,
        wharf_leveling_gauss,
        wharf_leveling_gain,
        wharf_leveling_compress,
    };
    if sortie_mode == 0.0 {
        WharfAudioStage::WharfStageLoudness(sortie_leveling)
    } else {
        WharfAudioStage::WharfStageDynamics(sortie_leveling)
    }
}
