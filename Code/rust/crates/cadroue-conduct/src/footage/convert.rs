use alloc::vec::Vec;

use cadroue_workbench::atelier::contract::{
    AtelierRefusal, AtelierTrackAnswer, AtelierTrackReading, AtelierTrackReason,
};
use cadroue_workbench::footage::contract::FootageStream;

use crate::footage::contract::{FootageTrackItem, FootageTrackSink, FootageTrackView};

fn footage_reason_convert(footage_reason: AtelierTrackReason) -> u8 {
    match footage_reason {
        AtelierTrackReason::AtelierTrackEmptiness => 2,
        AtelierTrackReason::AtelierTrackExclusion => 3,
        AtelierTrackReason::AtelierTrackStasis => 4,
    }
}

fn footage_refusal_convert(footage_refusal: AtelierRefusal) -> u8 {
    match footage_refusal {
        AtelierRefusal::AtelierRefusalAbsence => 5,
        AtelierRefusal::AtelierRefusalStaleness => 6,
        AtelierRefusal::AtelierRefusalRule => 7,
    }
}

fn footage_track_send(
    footage_reading: &AtelierTrackReading,
    footage_context: isize,
    footage_sink: FootageTrackSink,
) -> u8 {
    let footage_items: Vec<FootageTrackItem> = footage_reading
        .atelier_track_list
        .iter()
        .map(|footage_track| {
            let footage_coding_presence = u8::from(footage_track.atelier_track_coding.is_some());
            let footage_coding = footage_track.atelier_track_coding.as_deref().unwrap_or("");
            FootageTrackItem {
                footage_track_index: footage_track.atelier_track_index,
                footage_track_stream: match footage_track.atelier_track_stream {
                    FootageStream::FootageStreamVideo => 0,
                    FootageStream::FootageStreamAudio => 1,
                },
                footage_coding_presence,
                footage_track_selection: u8::from(footage_track.atelier_track_selection),
                footage_track_availability: u8::from(footage_track.atelier_track_availability),
                footage_coding_bytes: footage_coding.as_ptr(),
                footage_coding_length: footage_coding.len(),
            }
        })
        .collect();
    let footage_view = FootageTrackView {
        footage_track_list: footage_items.as_ptr(),
        footage_track_count: footage_items.len(),
        footage_track_opening: footage_reading.atelier_track_opening,
        footage_track_inheritance: u8::from(footage_reading.atelier_track_inheritance),
    };
    unsafe { footage_sink(footage_context, &footage_view) };
    1
}

pub(super) fn footage_read_format(
    footage_result: Result<AtelierTrackReading, AtelierRefusal>,
    footage_context: isize,
    footage_sink: FootageTrackSink,
) -> u8 {
    match footage_result {
        Ok(footage_reading) => footage_track_send(&footage_reading, footage_context, footage_sink),
        Err(footage_refusal) => footage_refusal_convert(footage_refusal),
    }
}

pub(super) fn footage_answer_format(
    footage_result: Result<AtelierTrackAnswer, AtelierRefusal>,
    footage_context: isize,
    footage_sink: FootageTrackSink,
) -> u8 {
    match footage_result {
        Ok(AtelierTrackAnswer::AtelierTrackAcceptance(footage_reading)) => {
            footage_track_send(&footage_reading, footage_context, footage_sink)
        }
        Ok(AtelierTrackAnswer::AtelierTrackRejection(footage_reason)) => {
            footage_reason_convert(footage_reason)
        }
        Err(footage_refusal) => footage_refusal_convert(footage_refusal),
    }
}
