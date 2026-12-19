use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};
use cadroue_workbench::itinerary::contract::{ItineraryAudioStage, ItineraryAudioValue};

pub(super) fn itinerary_value_read(itinerary_stage: &ItineraryAudioStage) -> Vec<String> {
    match &itinerary_stage.itinerary_stage_value {
        ItineraryAudioValue::ItineraryHighpassValue(itinerary_list)
        | ItineraryAudioValue::ItineraryLowpassValue(itinerary_list) => {
            itinerary_list.iter().map(ToString::to_string).collect()
        }
        ItineraryAudioValue::ItineraryNoiseValue(itinerary_list) => itinerary_list
            .iter()
            .enumerate()
            .map(|(itinerary_index, itinerary_value)| {
                if itinerary_index == 3 {
                    String::from(match *itinerary_value {
                        1.0 => "vinyl",
                        2.0 => "shellac",
                        _ => "white",
                    })
                } else {
                    itinerary_value.to_string()
                }
            })
            .collect(),
        ItineraryAudioValue::ItineraryVolumeValue(itinerary_value) => {
            vec![itinerary_value.to_string()]
        }
        ItineraryAudioValue::ItineraryEqualizerValue(itinerary_list) => {
            itinerary_list.iter().map(ToString::to_string).collect()
        }
        ItineraryAudioValue::ItineraryLevelingValue(
            itinerary_target,
            [
                itinerary_peak,
                itinerary_range,
                itinerary_mode,
                itinerary_flag,
                itinerary_frame,
                itinerary_gauss,
                itinerary_gain,
                itinerary_limit,
            ],
        ) => [
            itinerary_mode,
            itinerary_flag,
            itinerary_target,
            itinerary_peak,
            itinerary_range,
            itinerary_frame,
            itinerary_gauss,
            itinerary_gain,
            itinerary_limit,
        ]
        .into_iter()
        .map(ToString::to_string)
        .collect(),
    }
}

pub(super) fn itinerary_field_set(
    itinerary_stage: &mut ItineraryAudioStage,
    itinerary_field: &str,
    itinerary_input: &str,
) -> Option<()> {
    if itinerary_field == "preset" {
        return super::option::itinerary_option_apply(itinerary_stage, itinerary_input);
    }
    if itinerary_field == "active" {
        itinerary_stage.itinerary_stage_activity = itinerary_input.parse().ok()?;
        return Some(());
    }
    let itinerary_number_read = || {
        itinerary_input
            .parse::<f64>()
            .ok()
            .filter(|itinerary_item| itinerary_item.is_finite())
    };
    match &mut itinerary_stage.itinerary_stage_value {
        ItineraryAudioValue::ItineraryVolumeValue(itinerary_gain) if itinerary_field == "gain" => {
            *itinerary_gain = itinerary_number_read()?
        }
        ItineraryAudioValue::ItineraryHighpassValue(itinerary_list)
        | ItineraryAudioValue::ItineraryLowpassValue(itinerary_list) => {
            let itinerary_index = ["frequency", "stages", "poles", "resonance"]
                .iter()
                .position(|itinerary_item| *itinerary_item == itinerary_field)?;
            *itinerary_list.get_mut(itinerary_index)? = itinerary_number_read()?;
        }
        ItineraryAudioValue::ItineraryNoiseValue(itinerary_list) => {
            let itinerary_index = [
                "reduction",
                "floor",
                "track",
                "grain",
                "smoothness",
                "adaptivity",
                "residual",
            ]
            .iter()
            .position(|itinerary_item| *itinerary_item == itinerary_field)?;
            *itinerary_list.get_mut(itinerary_index)? = match itinerary_field {
                "track" => f64::from(itinerary_input.parse::<bool>().ok()?),
                "grain" => match itinerary_input {
                    "white" => 0.0,
                    "vinyl" => 1.0,
                    "shellac" => 2.0,
                    _ => return None,
                },
                _ => itinerary_number_read()?,
            };
        }
        ItineraryAudioValue::ItineraryLevelingValue(itinerary_target, itinerary_list) => {
            if itinerary_field == "target" {
                *itinerary_target = itinerary_number_read()?;
            } else {
                let itinerary_index = [
                    "peak", "range", "mode", "dual", "frame", "gauss", "gain", "compress",
                ]
                .iter()
                .position(|itinerary_item| *itinerary_item == itinerary_field)?;
                *itinerary_list.get_mut(itinerary_index)? = if itinerary_field == "mode" {
                    match itinerary_input {
                        "Loudness" => 0.0,
                        "Dynamic" => 1.0,
                        _ => return None,
                    }
                } else if itinerary_field == "dual" {
                    f64::from(itinerary_input.parse::<bool>().ok()?)
                } else {
                    itinerary_number_read()?
                };
            }
        }
        ItineraryAudioValue::ItineraryEqualizerValue(itinerary_list) => match itinerary_field {
            "add" => itinerary_list.extend([1000.0, 0.0]),
            "remove" => {
                let itinerary_index = itinerary_input.parse::<usize>().ok()?.checked_mul(2)?;
                let itinerary_limit = itinerary_index.checked_add(2)?;
                itinerary_list.get(itinerary_index..itinerary_limit)?;
                itinerary_list.drain(itinerary_index..itinerary_limit);
            }
            _ => {
                let (itinerary_role, itinerary_band) = itinerary_field.split_once(':')?;
                let itinerary_offset = match itinerary_role {
                    "freq" => 0,
                    "gain" => 1,
                    _ => return None,
                };
                let itinerary_index = itinerary_band
                    .parse::<usize>()
                    .ok()?
                    .checked_mul(2)?
                    .checked_add(itinerary_offset)?;
                *itinerary_list.get_mut(itinerary_index)? = itinerary_number_read()?;
            }
        },
        _ => return None,
    }
    Some(())
}
