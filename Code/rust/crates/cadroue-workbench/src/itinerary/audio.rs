use alloc::vec;
use alloc::vec::Vec;

use super::contract::{
    ItineraryAudioPlan, ItineraryAudioRetention, ItineraryAudioStage, ItineraryAudioValue,
    ItineraryRefusal, ItinerarySection, ItineraryStageKind,
};

pub(super) fn itinerary_plan_create() -> ItineraryAudioPlan {
    ItineraryAudioPlan {
        itinerary_audio_skip: false,
        itinerary_audio_stage: vec![
            ItineraryAudioStage {
                itinerary_stage_activity: false,
                itinerary_stage_value: ItineraryAudioValue::ItineraryHighpassValue([
                    80.0, 2.0, 2.0, 0.707,
                ]),
            },
            ItineraryAudioStage {
                itinerary_stage_activity: false,
                itinerary_stage_value: ItineraryAudioValue::ItineraryLowpassValue([
                    16000.0, 2.0, 2.0, 0.707,
                ]),
            },
            ItineraryAudioStage {
                itinerary_stage_activity: false,
                itinerary_stage_value: ItineraryAudioValue::ItineraryNoiseValue([
                    12.0, -25.0, 0.0, 0.0, 0.0, 0.0, -38.0,
                ]),
            },
            ItineraryAudioStage {
                itinerary_stage_activity: false,
                itinerary_stage_value: ItineraryAudioValue::ItineraryEqualizerValue(vec![
                    31.0, 0.0, 62.0, 0.0, 125.0, 0.0, 250.0, 0.0, 500.0, 0.0, 1000.0, 0.0, 2000.0,
                    0.0, 4000.0, 0.0, 8000.0, 0.0, 16000.0, 0.0,
                ]),
            },
            ItineraryAudioStage {
                itinerary_stage_activity: false,
                itinerary_stage_value: ItineraryAudioValue::ItineraryVolumeValue(0.0),
            },
            ItineraryAudioStage {
                itinerary_stage_activity: false,
                itinerary_stage_value: ItineraryAudioValue::ItineraryLevelingValue(
                    -21.0,
                    [-2.0, 8.0, 0.0, 0.0, 500.0, 31.0, 10.0, 0.0],
                ),
            },
        ],
    }
}

fn itinerary_stage_read(itinerary_stage: &ItineraryAudioStage) -> ItineraryStageKind {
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

fn itinerary_stage_set(
    itinerary_stages: &mut Vec<ItineraryAudioStage>,
    itinerary_stage: &ItineraryAudioStage,
) -> bool {
    let itinerary_kind = itinerary_stage_read(itinerary_stage);
    match itinerary_stages
        .iter_mut()
        .find(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind)
    {
        Some(itinerary_item) if *itinerary_item == *itinerary_stage => false,
        Some(itinerary_item) => {
            itinerary_item.clone_from(itinerary_stage);
            true
        }
        None => {
            itinerary_stages.push(itinerary_stage.clone());
            true
        }
    }
}

fn itinerary_sequence_build(
    mut itinerary_stages: Vec<ItineraryAudioStage>,
    itinerary_order: &[ItineraryStageKind],
) -> Vec<ItineraryAudioStage> {
    let mut itinerary_sequence = Vec::with_capacity(itinerary_stages.len());
    for &itinerary_kind in itinerary_order {
        if let Some(itinerary_slot) = itinerary_stages
            .iter()
            .position(|itinerary_stage| itinerary_stage_read(itinerary_stage) == itinerary_kind)
        {
            itinerary_sequence.push(itinerary_stages.remove(itinerary_slot));
        }
    }
    itinerary_sequence.append(&mut itinerary_stages);
    itinerary_sequence
}

pub(super) fn itinerary_retention_apply(
    itinerary_plan: &mut ItineraryAudioPlan,
    itinerary_retention: &ItineraryAudioRetention,
) {
    if let Some(itinerary_skip) = itinerary_retention.itinerary_retention_skip {
        itinerary_plan.itinerary_audio_skip = itinerary_skip;
    }
    for itinerary_retention_stage in &itinerary_retention.itinerary_retention_stage {
        let _ = itinerary_stage_set(
            &mut itinerary_plan.itinerary_audio_stage,
            itinerary_retention_stage,
        );
    }
    if !itinerary_retention.itinerary_retention_order.is_empty() {
        let itinerary_stages = core::mem::take(&mut itinerary_plan.itinerary_audio_stage);
        itinerary_plan.itinerary_audio_stage = itinerary_sequence_build(
            itinerary_stages,
            &itinerary_retention.itinerary_retention_order,
        );
    }
}

pub(super) fn itinerary_stage_update(
    itinerary_plan: &mut ItineraryAudioPlan,
    itinerary_retention: &mut ItineraryAudioRetention,
    itinerary_stage: ItineraryAudioStage,
) -> bool {
    let itinerary_kind = itinerary_stage_read(&itinerary_stage);
    let itinerary_alteration =
        itinerary_stage_set(&mut itinerary_plan.itinerary_audio_stage, &itinerary_stage);
    if let Some(itinerary_entry) = itinerary_retention
        .itinerary_retention_stage
        .iter_mut()
        .find(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind)
    {
        *itinerary_entry = itinerary_stage;
    }
    itinerary_alteration
}

pub(super) fn itinerary_order_apply(
    itinerary_plan: &mut ItineraryAudioPlan,
    itinerary_retention: &mut ItineraryAudioRetention,
    itinerary_order: &[ItineraryStageKind],
) -> bool {
    let itinerary_sequence: Vec<ItineraryStageKind> = itinerary_plan
        .itinerary_audio_stage
        .iter()
        .map(itinerary_stage_read)
        .collect();
    let itinerary_stages = core::mem::take(&mut itinerary_plan.itinerary_audio_stage);
    itinerary_plan.itinerary_audio_stage =
        itinerary_sequence_build(itinerary_stages, itinerary_order);
    let itinerary_alteration = itinerary_plan
        .itinerary_audio_stage
        .iter()
        .map(itinerary_stage_read)
        .ne(itinerary_sequence);
    if itinerary_alteration {
        let _ = itinerary_order_sync(itinerary_retention, itinerary_plan);
    }
    itinerary_alteration
}

pub(super) fn itinerary_section_persist(
    itinerary_retention: &mut ItineraryAudioRetention,
    itinerary_plan: &ItineraryAudioPlan,
    itinerary_section: ItinerarySection,
    itinerary_flag: bool,
) -> Result<bool, ItineraryRefusal> {
    let itinerary_alteration = match itinerary_section {
        ItinerarySection::ItinerarySectionSkip => {
            let itinerary_skip = itinerary_flag.then_some(itinerary_plan.itinerary_audio_skip);
            let itinerary_alteration =
                itinerary_retention.itinerary_retention_skip != itinerary_skip;
            itinerary_retention.itinerary_retention_skip = itinerary_skip;
            itinerary_alteration
        }
        ItinerarySection::ItinerarySectionStage(itinerary_kind) => {
            let itinerary_stage = itinerary_plan
                .itinerary_audio_stage
                .iter()
                .find(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind)
                .ok_or(ItineraryRefusal::ItineraryRefusalAbsence)?;
            if itinerary_flag {
                itinerary_stage_set(
                    &mut itinerary_retention.itinerary_retention_stage,
                    itinerary_stage,
                )
            } else if let Some(itinerary_slot) = itinerary_retention
                .itinerary_retention_stage
                .iter()
                .position(|itinerary_item| itinerary_stage_read(itinerary_item) == itinerary_kind)
            {
                itinerary_retention
                    .itinerary_retention_stage
                    .remove(itinerary_slot);
                true
            } else {
                false
            }
        }
    };
    Ok(itinerary_alteration | itinerary_order_sync(itinerary_retention, itinerary_plan))
}

fn itinerary_order_sync(
    itinerary_retention: &mut ItineraryAudioRetention,
    itinerary_plan: &ItineraryAudioPlan,
) -> bool {
    if itinerary_retention.itinerary_retention_stage.is_empty()
        && itinerary_retention.itinerary_retention_skip.is_none()
    {
        if itinerary_retention.itinerary_retention_order.is_empty() {
            return false;
        }
        itinerary_retention.itinerary_retention_order.clear();
        return true;
    }
    let itinerary_order: Vec<ItineraryStageKind> = itinerary_plan
        .itinerary_audio_stage
        .iter()
        .map(itinerary_stage_read)
        .collect();
    if itinerary_retention.itinerary_retention_order == itinerary_order {
        return false;
    }
    itinerary_retention.itinerary_retention_order = itinerary_order;
    true
}

pub(super) fn itinerary_retention_check(itinerary_retention: &ItineraryAudioRetention) -> bool {
    !itinerary_retention.itinerary_retention_stage.is_empty()
        || itinerary_retention.itinerary_retention_skip.is_some()
        || !itinerary_retention.itinerary_retention_order.is_empty()
}
