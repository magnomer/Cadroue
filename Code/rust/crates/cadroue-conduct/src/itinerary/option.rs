use super::ItineraryAudioStage;
use cadroue_workbench::itinerary::contract::ItineraryAudioValue;

pub(super) fn itinerary_option_apply(
    itinerary_stage: &mut ItineraryAudioStage,
    itinerary_option: &str,
) -> Option<()> {
    match &mut itinerary_stage.itinerary_stage_value {
        ItineraryAudioValue::ItineraryEqualizerValue(itinerary_list) => {
            let itinerary_gain_list = match itinerary_option {
                "Flat" => [0; 10],
                "BassBoost" => [5, 5, 4, 2, 0, 0, 0, 0, 0, 0],
                "Bright" => [-2, -2, -1, 0, 0, 1, 2, 3, 4, 4],
                "Warm" => [1, 2, 3, 3, 1, 0, -1, -2, -2, -1],
                "Loudness" => [4, 4, 3, 1, 0, -1, 0, 2, 3, 4],
                "Vocal" => [-4, -3, -2, -1, 1, 2, 3, 2, 0, 0],
                "Deess" => [0, 0, 0, 0, 0, 0, 0, -2, -5, -2],
                "Podcast" => [-6, -4, -2, 0, 1, 2, 2, 1, 0, -2],
                "Telephone" => [-12, -12, -10, -4, 2, 3, 2, -5, -12, -12],
                _ => return None,
            };
            *itinerary_list = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
                .into_iter()
                .zip(itinerary_gain_list)
                .flat_map(|(itinerary_frequency, itinerary_gain)| {
                    [f64::from(itinerary_frequency), f64::from(itinerary_gain)]
                })
                .collect();
        }
        ItineraryAudioValue::ItineraryLevelingValue(
            itinerary_target,
            [
                itinerary_peak,
                itinerary_range,
                itinerary_mode,
                _,
                itinerary_frame,
                itinerary_gauss,
                itinerary_gain,
                itinerary_limit,
            ],
        ) => {
            if *itinerary_mode == 0.0 {
                (*itinerary_target, *itinerary_peak, *itinerary_range) = match itinerary_option {
                    "Loud" => (-10.0, -1.0, 7.0),
                    "Streaming" => (-14.0, -1.0, 11.0),
                    "Podcast" => (-16.0, -1.5, 7.0),
                    "Medium" => (-18.0, -1.5, 11.0),
                    "Dialogue" => (-20.0, -2.0, 7.0),
                    "Audiobook" => (-21.0, -2.0, 8.0),
                    "Broadcast" => (-23.0, -1.0, 15.0),
                    "TV" => (-24.0, -2.0, 15.0),
                    "Film" => (-27.0, -2.0, 20.0),
                    _ => return None,
                };
            } else {
                (
                    *itinerary_frame,
                    *itinerary_gauss,
                    *itinerary_gain,
                    *itinerary_limit,
                ) = match itinerary_option {
                    "Gentle" => (500.0, 31.0, 4.0, 0.0),
                    "Leveler" => (500.0, 31.0, 10.0, 0.0),
                    "Voice" => (250.0, 15.0, 12.0, 5.0),
                    "Aggressive" => (100.0, 7.0, 20.0, 10.0),
                    "Music" => (750.0, 51.0, 6.0, 0.0),
                    _ => return None,
                };
            }
        }
        _ => return None,
    }
    Some(())
}
