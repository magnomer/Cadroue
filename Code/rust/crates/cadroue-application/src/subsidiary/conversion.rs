use alloc::vec::Vec;

use cadroue_domain::notary::contract::{
    NotaryObservation, NotaryPresence, NotaryRatio, NotaryRefusal, NotarySize, NotaryStream,
    NotaryStreamObservation, NotarySummary, NotaryVerdict,
};

use super::contract::{
    SubsidiaryCleanup, SubsidiaryDiagnostic, SubsidiaryPresence, SubsidiaryRatio,
    SubsidiaryRefusal, SubsidiarySize, SubsidiaryStream, SubsidiarySummary, SubsidiaryTrack,
    SubsidiaryVerdict,
};

pub(super) fn subsidiary_tracks_convert(
    subsidiary_observation: &NotaryObservation,
) -> Vec<SubsidiaryTrack> {
    subsidiary_observation
        .notary_observation_streams
        .iter()
        .map(subsidiary_track_convert)
        .collect()
}

fn subsidiary_track_convert(subsidiary_track: &NotaryStreamObservation) -> SubsidiaryTrack {
    let subsidiary_track_coding = match subsidiary_track.notary_stream_kind {
        NotaryStream::NotaryStreamVideo => subsidiary_track
            .notary_stream_video
            .as_ref()
            .and_then(|subsidiary_video| subsidiary_video.notary_video_encoding.clone()),
        NotaryStream::NotaryStreamAudio => subsidiary_track
            .notary_stream_audio
            .as_ref()
            .and_then(|subsidiary_audio| subsidiary_audio.notary_audio_encoding.clone()),
    };
    SubsidiaryTrack {
        subsidiary_track_index: subsidiary_track.notary_stream_index,
        subsidiary_track_stream: subsidiary_stream_convert(subsidiary_track.notary_stream_kind),
        subsidiary_track_coding,
    }
}

pub(super) fn subsidiary_channel_read(subsidiary_observation: &NotaryObservation) -> Option<u32> {
    subsidiary_observation
        .notary_observation_streams
        .iter()
        .find(|subsidiary_track| {
            subsidiary_track.notary_stream_kind == NotaryStream::NotaryStreamAudio
        })
        .and_then(|subsidiary_track| subsidiary_track.notary_stream_audio.as_ref())
        .and_then(|subsidiary_audio| subsidiary_audio.notary_audio_channel)
}

pub(super) fn subsidiary_summary_convert(
    subsidiary_summary: NotarySummary,
    subsidiary_channel: Option<u32>,
) -> SubsidiarySummary {
    SubsidiarySummary {
        subsidiary_summary_duration: subsidiary_summary.notary_summary_duration,
        subsidiary_summary_video: subsidiary_presence_convert(
            subsidiary_summary.notary_summary_video,
        ),
        subsidiary_summary_audio: subsidiary_presence_convert(
            subsidiary_summary.notary_summary_audio,
        ),
        subsidiary_summary_size: subsidiary_size_convert(subsidiary_summary.notary_summary_size),
        subsidiary_summary_origin: subsidiary_summary.notary_summary_origin,
        subsidiary_summary_coding: subsidiary_summary.notary_summary_coding,
        subsidiary_summary_rate: subsidiary_summary
            .notary_summary_rate
            .map(subsidiary_ratio_convert),
        subsidiary_summary_samplerate: subsidiary_summary.notary_summary_samplerate,
        subsidiary_summary_channel: subsidiary_channel,
    }
}

pub(super) fn subsidiary_refusal_convert(subsidiary_refusal: NotaryRefusal) -> SubsidiaryRefusal {
    match subsidiary_refusal {
        NotaryRefusal::NotaryRefusalInvocation(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalInvocation(SubsidiaryDiagnostic)
        }
        NotaryRefusal::NotaryRefusalUnavailability(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalUnavailability(SubsidiaryDiagnostic)
        }
        NotaryRefusal::NotaryRefusalMedia(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalMedia(SubsidiaryDiagnostic)
        }
        NotaryRefusal::NotaryRefusalResponse(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalResponse(SubsidiaryDiagnostic)
        }
        NotaryRefusal::NotaryRefusalLimit(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalLimit(SubsidiaryDiagnostic)
        }
        NotaryRefusal::NotaryRefusalTimeout(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalTimeout(SubsidiaryDiagnostic)
        }
        NotaryRefusal::NotaryRefusalCancellation(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalCancellation
        }
        NotaryRefusal::NotaryRefusalCleanup(_) => {
            SubsidiaryRefusal::SubsidiaryRefusalCleanup(SubsidiaryCleanup)
        }
    }
}

pub(super) fn subsidiary_fault_convert(subsidiary_verdict: NotaryVerdict) -> SubsidiaryVerdict {
    match subsidiary_verdict {
        NotaryVerdict::NotaryDurationFault => SubsidiaryVerdict::SubsidiaryDurationFault,
        NotaryVerdict::NotaryStreamFault => SubsidiaryVerdict::SubsidiaryStreamFault,
        NotaryVerdict::NotaryTimingFault => SubsidiaryVerdict::SubsidiaryTimingFault,
        NotaryVerdict::NotaryWidthFault => SubsidiaryVerdict::SubsidiaryWidthFault,
        NotaryVerdict::NotaryHeightFault => SubsidiaryVerdict::SubsidiaryHeightFault,
        NotaryVerdict::NotaryAspectFault => SubsidiaryVerdict::SubsidiaryAspectFault,
        NotaryVerdict::NotaryRateFault(subsidiary_stream) => {
            SubsidiaryVerdict::SubsidiaryRateFault(subsidiary_stream_convert(subsidiary_stream))
        }
        NotaryVerdict::NotaryChannelFault => SubsidiaryVerdict::SubsidiaryChannelFault,
        NotaryVerdict::NotaryEncodingFault(subsidiary_stream) => {
            SubsidiaryVerdict::SubsidiaryEncodingFault(subsidiary_stream_convert(subsidiary_stream))
        }
    }
}

fn subsidiary_presence_convert(subsidiary_presence: NotaryPresence) -> SubsidiaryPresence {
    match subsidiary_presence {
        NotaryPresence::NotaryPresenceExistence => SubsidiaryPresence::SubsidiaryPresenceExistence,
        NotaryPresence::NotaryPresenceAbsence => SubsidiaryPresence::SubsidiaryPresenceAbsence,
    }
}

fn subsidiary_ratio_convert(subsidiary_ratio: NotaryRatio) -> SubsidiaryRatio {
    SubsidiaryRatio {
        subsidiary_ratio_numerator: subsidiary_ratio.notary_rational_numerator,
        subsidiary_ratio_denominator: subsidiary_ratio.notary_rational_denominator,
    }
}

fn subsidiary_size_convert(subsidiary_size: NotarySize) -> SubsidiarySize {
    match subsidiary_size {
        NotarySize::NotarySizeDimensions {
            notary_size_width,
            notary_size_height,
        } => SubsidiarySize::SubsidiarySizeDimension {
            subsidiary_size_width: notary_size_width,
            subsidiary_size_height: notary_size_height,
        },
        NotarySize::NotarySizeFraction => SubsidiarySize::SubsidiarySizeFraction,
        NotarySize::NotarySizeMultiplicity {
            notary_size_width,
            notary_size_height,
        } => SubsidiarySize::SubsidiarySizeMultiplicity {
            subsidiary_size_width: notary_size_width,
            subsidiary_size_height: notary_size_height,
        },
        NotarySize::NotarySizeAbsence => SubsidiarySize::SubsidiarySizeAbsence,
    }
}

fn subsidiary_stream_convert(subsidiary_stream: NotaryStream) -> SubsidiaryStream {
    match subsidiary_stream {
        NotaryStream::NotaryStreamVideo => SubsidiaryStream::SubsidiaryStreamVideo,
        NotaryStream::NotaryStreamAudio => SubsidiaryStream::SubsidiaryStreamAudio,
    }
}

fn subsidiary_cancellation_find(subsidiary_refusal: &NotaryRefusal) -> bool {
    match subsidiary_refusal {
        NotaryRefusal::NotaryRefusalCancellation(_) => true,
        NotaryRefusal::NotaryRefusalCleanup(subsidiary_cleanup) => {
            subsidiary_cancellation_find(&subsidiary_cleanup.notary_cleanup_initiator)
        }
        _ => false,
    }
}

pub(super) fn subsidiary_refusal_resolve(
    subsidiary_refusal: NotaryRefusal,
    subsidiary_cancellation: bool,
) -> SubsidiaryRefusal {
    if subsidiary_cancellation_find(&subsidiary_refusal) || subsidiary_cancellation {
        SubsidiaryRefusal::SubsidiaryRefusalCancellation
    } else {
        subsidiary_refusal_convert(subsidiary_refusal)
    }
}
