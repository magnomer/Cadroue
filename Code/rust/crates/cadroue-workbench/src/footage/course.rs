use core::sync::atomic::Ordering;

use cadroue_application::subsidiary::contract::{
    SubsidiaryObservation, SubsidiaryPresence, SubsidiaryRefusal, SubsidiarySize, SubsidiaryStream,
    SubsidiarySummary, SubsidiaryTrack,
};

use crate::footage::contract::{
    FootageCounter, FootageObservation, FootageObservationReading, FootagePresence, FootageRefusal,
    FootageSize, FootageSourceAnswer, FootageSourceReply, FootageStream, FootageTrack,
};

pub(super) fn footage_counter_create(
    footage_counter: &FootageCounter,
) -> Result<u64, FootageRefusal> {
    footage_counter
        .footage_value
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |footage_value| {
            footage_value.checked_add(1)
        })
        .map(|footage_value| footage_value + 1)
        .map_err(|_| FootageRefusal::FootageRefusalExhaustion)
}

pub(super) fn footage_answer_create(
    footage_source_reply: FootageSourceReply,
) -> FootageSourceAnswer {
    FootageSourceAnswer {
        footage_source_reply,
        footage_source_finality: false,
    }
}

fn footage_observation_convert(footage_summary: SubsidiarySummary) -> FootageObservation {
    FootageObservation {
        footage_observation_duration: footage_summary.subsidiary_summary_duration,
        footage_observation_video: footage_presence_convert(
            footage_summary.subsidiary_summary_video,
        ),
        footage_observation_audio: footage_presence_convert(
            footage_summary.subsidiary_summary_audio,
        ),
        footage_observation_size: footage_size_convert(footage_summary.subsidiary_summary_size),
        footage_observation_origin: footage_summary.subsidiary_summary_origin,
        footage_observation_coding: footage_summary.subsidiary_summary_coding,
        footage_observation_rate: footage_summary
            .subsidiary_summary_rate
            .map(|footage_ratio| {
                (
                    footage_ratio.subsidiary_ratio_numerator,
                    footage_ratio.subsidiary_ratio_denominator,
                )
            }),
        footage_observation_samplerate: footage_summary.subsidiary_summary_samplerate,
        footage_observation_channel: footage_summary.subsidiary_summary_channel,
    }
}

pub(super) fn footage_reading_convert(
    footage_observation: SubsidiaryObservation,
) -> FootageObservationReading {
    FootageObservationReading {
        footage_reading_observation: footage_observation_convert(
            footage_observation.subsidiary_observation_summary,
        ),
        footage_reading_tracks: footage_observation
            .subsidiary_observation_tracks
            .into_iter()
            .map(footage_track_convert)
            .collect(),
    }
}

fn footage_track_convert(footage_track: SubsidiaryTrack) -> FootageTrack {
    FootageTrack {
        footage_track_index: footage_track.subsidiary_track_index,
        footage_track_stream: footage_stream_convert(footage_track.subsidiary_track_stream),
        footage_track_coding: footage_track.subsidiary_track_coding,
    }
}

fn footage_stream_convert(footage_stream: SubsidiaryStream) -> FootageStream {
    match footage_stream {
        SubsidiaryStream::SubsidiaryStreamVideo => FootageStream::FootageStreamVideo,
        SubsidiaryStream::SubsidiaryStreamAudio => FootageStream::FootageStreamAudio,
    }
}

pub(super) fn footage_refusal_convert(footage_refusal: SubsidiaryRefusal) -> FootageRefusal {
    match footage_refusal {
        SubsidiaryRefusal::SubsidiaryRefusalCancellation => {
            FootageRefusal::FootageRefusalCancellation
        }
        SubsidiaryRefusal::SubsidiaryRefusalUnavailability(_) => {
            FootageRefusal::FootageRefusalAbsence
        }
        SubsidiaryRefusal::SubsidiaryRefusalFault(_) => FootageRefusal::FootageRefusalFault,
        SubsidiaryRefusal::SubsidiaryRefusalInvocation(_)
        | SubsidiaryRefusal::SubsidiaryRefusalMedia(_)
        | SubsidiaryRefusal::SubsidiaryRefusalResponse(_)
        | SubsidiaryRefusal::SubsidiaryRefusalLimit(_)
        | SubsidiaryRefusal::SubsidiaryRefusalTimeout(_)
        | SubsidiaryRefusal::SubsidiaryRefusalCleanup(_) => {
            FootageRefusal::FootageRefusalAcquisition
        }
    }
}

fn footage_presence_convert(footage_presence: SubsidiaryPresence) -> FootagePresence {
    match footage_presence {
        SubsidiaryPresence::SubsidiaryPresenceExistence => {
            FootagePresence::FootagePresenceExistence
        }
        SubsidiaryPresence::SubsidiaryPresenceAbsence => FootagePresence::FootagePresenceAbsence,
    }
}

fn footage_size_convert(footage_size: SubsidiarySize) -> FootageSize {
    match footage_size {
        SubsidiarySize::SubsidiarySizeDimension {
            subsidiary_size_width,
            subsidiary_size_height,
        } => FootageSize::FootageSizeDimensions {
            footage_size_width: subsidiary_size_width,
            footage_size_height: subsidiary_size_height,
        },
        SubsidiarySize::SubsidiarySizeFraction => FootageSize::FootageSizeFraction,
        SubsidiarySize::SubsidiarySizeMultiplicity { .. } => FootageSize::FootageSizeMultiplicity,
        SubsidiarySize::SubsidiarySizeAbsence => FootageSize::FootageSizeAbsence,
    }
}
