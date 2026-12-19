use alloc::vec::Vec;

use cadroue_workbench::itinerary::contract::{
    ItineraryAudioPlan, ItineraryAudioStage, ItineraryAudioValue, ItineraryRefusal,
    ItinerarySection, ItineraryStageKind,
};

pub(super) fn itinerary_reply_read(itinerary_result: Result<bool, ItineraryRefusal>) -> u8 {
    match itinerary_result {
        Ok(true) => 0,
        Ok(false) => 7,
        Err(ItineraryRefusal::ItineraryRefusalIdentifier) => 1,
        Err(ItineraryRefusal::ItineraryRefusalOccupancy) => 2,
        Err(ItineraryRefusal::ItineraryRefusalAbsence) => 3,
        Err(ItineraryRefusal::ItineraryRefusalIncompatibility) => 4,
        Err(ItineraryRefusal::ItineraryRefusalDisablement) => 5,
        Err(ItineraryRefusal::ItineraryRefusalPropagation) => 8,
    }
}

pub(super) fn itinerary_stage_read(itinerary_stage: &ItineraryAudioStage) -> ItineraryStageKind {
    match &itinerary_stage.itinerary_stage_value {
        ItineraryAudioValue::ItineraryHighpassValue(_) => {
            ItineraryStageKind::ItineraryStageHighpass
        }
        ItineraryAudioValue::ItineraryLowpassValue(_) => ItineraryStageKind::ItineraryStageLowpass,
        ItineraryAudioValue::ItineraryNoiseValue(_) => ItineraryStageKind::ItineraryStageNoise,
        ItineraryAudioValue::ItineraryEqualizerValue(_) => {
            ItineraryStageKind::ItineraryStageEqualizer
        }
        ItineraryAudioValue::ItineraryVolumeValue(_) => ItineraryStageKind::ItineraryStageVolume,
        ItineraryAudioValue::ItineraryLevelingValue(_, _) => {
            ItineraryStageKind::ItineraryStageLeveling
        }
    }
}

pub(super) fn itinerary_section_read(itinerary_name: &str) -> Option<ItinerarySection> {
    Some(ItinerarySection::ItinerarySectionStage(
        match itinerary_name {
            "highpass" => ItineraryStageKind::ItineraryStageHighpass,
            "lowpass" => ItineraryStageKind::ItineraryStageLowpass,
            "noise" => ItineraryStageKind::ItineraryStageNoise,
            "equalizer" => ItineraryStageKind::ItineraryStageEqualizer,
            "volume" => ItineraryStageKind::ItineraryStageVolume,
            "normalize" => ItineraryStageKind::ItineraryStageLeveling,
            "skip" => return Some(ItinerarySection::ItinerarySectionSkip),
            _ => return None,
        },
    ))
}

pub(super) fn itinerary_key_read(itinerary_kind: ItineraryStageKind) -> &'static str {
    match itinerary_kind {
        ItineraryStageKind::ItineraryStageHighpass => "highpass",
        ItineraryStageKind::ItineraryStageLowpass => "lowpass",
        ItineraryStageKind::ItineraryStageNoise => "noise",
        ItineraryStageKind::ItineraryStageEqualizer => "equalizer",
        ItineraryStageKind::ItineraryStageVolume => "volume",
        ItineraryStageKind::ItineraryStageLeveling => "normalize",
    }
}

pub(super) fn itinerary_direction_move(
    itinerary_plan: &ItineraryAudioPlan,
    itinerary_stage: ItineraryStageKind,
    itinerary_direction: i32,
) -> Result<Vec<ItineraryStageKind>, u8> {
    if !matches!(itinerary_direction, -1 | 1) {
        return Err(6);
    }
    let mut itinerary_order: Vec<_> = itinerary_plan
        .itinerary_audio_stage
        .iter()
        .map(itinerary_stage_read)
        .collect();
    let itinerary_current = itinerary_order
        .iter()
        .position(|itinerary_item| *itinerary_item == itinerary_stage)
        .ok_or(3u8)?;
    let itinerary_target = if itinerary_direction < 0 {
        itinerary_current.checked_sub(1)
    } else {
        itinerary_current
            .checked_add(1)
            .filter(|itinerary_index| *itinerary_index < itinerary_order.len())
    }
    .ok_or(6u8)?;
    let itinerary_entry = itinerary_order.remove(itinerary_current);
    itinerary_order.insert(itinerary_target, itinerary_entry);
    Ok(itinerary_order)
}
