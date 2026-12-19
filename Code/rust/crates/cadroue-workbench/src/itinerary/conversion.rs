use alloc::string::String;

use cadroue_application::vault::contract::{
    VaultAudioEntry, VaultAudioPlan, VaultAudioRetention, VaultAudioStage, VaultAudioValue,
    VaultFailure,
};

use super::contract::{ItineraryAudioPlan, ItineraryAudioStage, ItineraryAudioValue};

pub(super) fn itinerary_failure_format(itinerary_failure: VaultFailure) -> String {
    match itinerary_failure {
        VaultFailure::VaultPathFailure(itinerary_message)
        | VaultFailure::VaultStorageFailure(itinerary_message) => itinerary_message,
        VaultFailure::VaultInvalidFailure => String::from("Audio record is invalid."),
        VaultFailure::VaultCorruptFailure => String::from("Audio record is corrupt."),
    }
}

pub(super) fn itinerary_plan_read(itinerary_plan: VaultAudioPlan) -> ItineraryAudioPlan {
    ItineraryAudioPlan {
        itinerary_audio_skip: itinerary_plan.vault_audio_skip,
        itinerary_audio_stage: itinerary_plan
            .vault_audio_stage
            .into_iter()
            .map(itinerary_stage_read)
            .collect(),
    }
}

pub(super) fn itinerary_entry_build(
    itinerary_plan: &ItineraryAudioPlan,
    itinerary_retention: Option<VaultAudioRetention>,
) -> VaultAudioEntry {
    VaultAudioEntry {
        vault_audio_plan: VaultAudioPlan {
            vault_audio_skip: itinerary_plan.itinerary_audio_skip,
            vault_audio_stage: itinerary_plan
                .itinerary_audio_stage
                .iter()
                .map(itinerary_stage_build)
                .collect(),
        },
        vault_audio_retention: itinerary_retention,
    }
}

fn itinerary_stage_read(itinerary_stage: VaultAudioStage) -> ItineraryAudioStage {
    ItineraryAudioStage {
        itinerary_stage_activity: itinerary_stage.vault_stage_activity,
        itinerary_stage_value: match itinerary_stage.vault_stage_value {
            VaultAudioValue::VaultHighpassValue(itinerary_value) => {
                ItineraryAudioValue::ItineraryHighpassValue(itinerary_value)
            }
            VaultAudioValue::VaultLowpassValue(itinerary_value) => {
                ItineraryAudioValue::ItineraryLowpassValue(itinerary_value)
            }
            VaultAudioValue::VaultNoiseValue(itinerary_value) => {
                ItineraryAudioValue::ItineraryNoiseValue(itinerary_value)
            }
            VaultAudioValue::VaultEqualizerValue(itinerary_values) => {
                ItineraryAudioValue::ItineraryEqualizerValue(itinerary_values)
            }
            VaultAudioValue::VaultVolumeValue(itinerary_value) => {
                ItineraryAudioValue::ItineraryVolumeValue(itinerary_value)
            }
            VaultAudioValue::VaultLevelingValue(itinerary_threshold, itinerary_limit) => {
                ItineraryAudioValue::ItineraryLevelingValue(itinerary_threshold, itinerary_limit)
            }
        },
    }
}

fn itinerary_stage_build(itinerary_stage: &ItineraryAudioStage) -> VaultAudioStage {
    VaultAudioStage {
        vault_stage_activity: itinerary_stage.itinerary_stage_activity,
        vault_stage_value: match &itinerary_stage.itinerary_stage_value {
            ItineraryAudioValue::ItineraryHighpassValue(itinerary_value) => {
                VaultAudioValue::VaultHighpassValue(*itinerary_value)
            }
            ItineraryAudioValue::ItineraryLowpassValue(itinerary_value) => {
                VaultAudioValue::VaultLowpassValue(*itinerary_value)
            }
            ItineraryAudioValue::ItineraryNoiseValue(itinerary_value) => {
                VaultAudioValue::VaultNoiseValue(*itinerary_value)
            }
            ItineraryAudioValue::ItineraryEqualizerValue(itinerary_values) => {
                VaultAudioValue::VaultEqualizerValue(itinerary_values.clone())
            }
            ItineraryAudioValue::ItineraryVolumeValue(itinerary_value) => {
                VaultAudioValue::VaultVolumeValue(*itinerary_value)
            }
            ItineraryAudioValue::ItineraryLevelingValue(itinerary_threshold, itinerary_limit) => {
                VaultAudioValue::VaultLevelingValue(*itinerary_threshold, *itinerary_limit)
            }
        },
    }
}
