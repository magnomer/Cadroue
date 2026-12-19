use alloc::vec::Vec;
use core::num::NonZeroU32;

use crate::waybill::contract::{
    AcousticianEntry, AcousticianIntent, AcousticianOutput, AcousticianStage,
};

pub(super) fn acoustician_intent_resolve(
    acoustician_intent: &AcousticianIntent,
    acoustician_sample_rate: Option<NonZeroU32>,
) -> Vec<AcousticianEntry> {
    if acoustician_intent.acoustician_intent_skip {
        return Vec::new();
    }

    let acoustician_frequency_check = |acoustician_frequency: f64| {
        acoustician_sample_rate.is_none_or(|acoustician_rate| {
            acoustician_frequency < f64::from(acoustician_rate.get()) / 2.0
        })
    };

    acoustician_intent
        .acoustician_intent_steps
        .iter()
        .enumerate()
        .filter_map(|(acoustician_index, acoustician_item)| {
            if !acoustician_item.acoustician_output_activity {
                return None;
            }
            let acoustician_output = match &acoustician_item.acoustician_output_stage {
                AcousticianStage::AcousticianStageVolume {
                    acoustician_output_gain,
                } if *acoustician_output_gain != 0.0 => acoustician_item.clone(),
                AcousticianStage::AcousticianStageLoudness(_)
                | AcousticianStage::AcousticianStageDynamics(_) => acoustician_item.clone(),
                AcousticianStage::AcousticianStageNoise {
                    acoustician_output_reduction,
                    ..
                } if *acoustician_output_reduction >= 0.01 => acoustician_item.clone(),
                AcousticianStage::AcousticianStageHighpass(acoustician_passband_setting)
                | AcousticianStage::AcousticianStageLowpass(acoustician_passband_setting)
                    if acoustician_frequency_check(
                        acoustician_passband_setting.acoustician_passband_frequency,
                    ) =>
                {
                    acoustician_item.clone()
                }
                AcousticianStage::AcousticianStageEqualizer {
                    acoustician_output_bands,
                } => {
                    let acoustician_bands: Vec<_> = acoustician_output_bands
                        .iter()
                        .copied()
                        .filter(|acoustician_band| {
                            acoustician_band.acoustician_band_gain != 0.0
                                && acoustician_frequency_check(
                                    acoustician_band.acoustician_band_frequency,
                                )
                        })
                        .collect();
                    if acoustician_bands.is_empty() {
                        return None;
                    }
                    AcousticianOutput {
                        acoustician_output_activity: true,
                        acoustician_output_stage: AcousticianStage::AcousticianStageEqualizer {
                            acoustician_output_bands: acoustician_bands,
                        },
                    }
                }
                _ => return None,
            };

            Some(AcousticianEntry {
                acoustician_entry_index: acoustician_index,
                acoustician_entry_output: acoustician_output,
            })
        })
        .collect()
}
