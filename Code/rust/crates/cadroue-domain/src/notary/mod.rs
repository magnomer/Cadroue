pub mod contract;

use alloc::collections::BTreeSet;

use crate::notary::contract::{
    NotaryContract, NotaryObservation, NotaryPresence, NotaryRatio, NotarySize, NotaryStream,
    NotaryStreamObservation, NotarySummary, NotaryVerdict, NotaryVideoObservation,
};

pub struct NotaryEntrance;

impl NotaryContract for NotaryEntrance {
    fn notary_summary_resolve(
        notary_observation: NotaryObservation,
    ) -> Result<NotarySummary, NotaryVerdict> {
        notary_observation_validate(&notary_observation)?;
        let notary_duration = notary_observation
            .notary_observation_container
            .notary_span_duration
            .map(|notary_microseconds| {
                u128::try_from(notary_microseconds)
                    .map(|notary_value| notary_value * 1000)
                    .map_err(|_| NotaryVerdict::NotaryDurationFault)
            })
            .transpose()?;
        let notary_origin = notary_observation
            .notary_observation_container
            .notary_span_origin
            .map(|notary_microseconds| {
                notary_microseconds
                    .checked_mul(1000)
                    .ok_or(NotaryVerdict::NotaryTimingFault)
            })
            .transpose()?;
        let notary_bitrate = notary_observation
            .notary_observation_bitrate
            .filter(|&notary_value| notary_value > 0);
        let mut notary_videos = 0usize;
        let mut notary_audios = 0usize;
        let mut notary_size = NotarySize::NotarySizeAbsence;
        let mut notary_coding = None;
        let mut notary_audio_coding = None;
        let mut notary_rate = None;
        let mut notary_samplerate = None;
        let mut notary_pixel = None;
        let mut notary_range = None;
        let mut notary_aspect = None;
        let mut notary_rotation = None;
        for notary_stream in notary_observation.notary_observation_streams {
            match notary_stream.notary_stream_kind {
                NotaryStream::NotaryStreamVideo => {
                    notary_videos += 1;
                    notary_size = if notary_videos == 1 {
                        if let Some(notary_video) = notary_stream.notary_stream_video {
                            notary_coding = notary_video.notary_video_encoding;
                            notary_rate = notary_video.notary_video_rate;
                            notary_pixel = notary_video.notary_video_pixel;
                            notary_range = notary_video.notary_video_range;
                            notary_rotation = notary_video.notary_video_rotation;
                            notary_aspect = notary_video.notary_video_aspect.map(|notary_ratio| {
                                let (notary_rational_numerator, notary_rational_denominator) =
                                    notary_pair_resolve(
                                        notary_ratio.notary_rational_numerator,
                                        notary_ratio.notary_rational_denominator,
                                        notary_rotation,
                                    );
                                NotaryRatio {
                                    notary_rational_numerator,
                                    notary_rational_denominator,
                                }
                            });
                            notary_size_create(
                                notary_video.notary_video_width,
                                notary_video.notary_video_height,
                                notary_rotation,
                            )
                        } else {
                            NotarySize::NotarySizeFraction
                        }
                    } else {
                        match notary_size {
                            NotarySize::NotarySizeDimensions {
                                notary_size_width,
                                notary_size_height,
                            } => NotarySize::NotarySizeMultiplicity {
                                notary_size_width: Some(notary_size_width),
                                notary_size_height: Some(notary_size_height),
                            },
                            NotarySize::NotarySizeMultiplicity { .. } => notary_size,
                            _ => NotarySize::NotarySizeMultiplicity {
                                notary_size_width: None,
                                notary_size_height: None,
                            },
                        }
                    };
                }
                NotaryStream::NotaryStreamAudio => {
                    notary_audios += 1;
                    if let Some(notary_audio) = notary_stream.notary_stream_audio {
                        if notary_samplerate.is_none() {
                            notary_samplerate = notary_audio.notary_audio_rate;
                        }
                        if notary_audio_coding.is_none() {
                            notary_audio_coding = notary_audio.notary_audio_encoding;
                        }
                    }
                }
            }
        }
        Ok(NotarySummary {
            notary_summary_duration: notary_duration,
            notary_summary_video: notary_presence_create(notary_videos),
            notary_summary_audio: notary_presence_create(notary_audios),
            notary_summary_size: notary_size,
            notary_summary_origin: notary_origin,
            notary_summary_coding: notary_coding,
            notary_audio_coding,
            notary_summary_bitrate: notary_bitrate,
            notary_summary_rate: notary_rate,
            notary_summary_samplerate: notary_samplerate,
            notary_summary_pixel: notary_pixel,
            notary_summary_range: notary_range,
            notary_summary_aspect: notary_aspect,
            notary_summary_rotation: notary_rotation,
        })
    }
}

fn notary_observation_validate(
    notary_observation: &NotaryObservation,
) -> Result<(), NotaryVerdict> {
    if notary_negative_check(
        notary_observation
            .notary_observation_container
            .notary_span_duration,
    ) {
        return Err(NotaryVerdict::NotaryDurationFault);
    }
    let mut notary_stream_indices = BTreeSet::new();
    for notary_stream in &notary_observation.notary_observation_streams {
        if !notary_stream_indices.insert(notary_stream.notary_stream_index) {
            return Err(NotaryVerdict::NotaryStreamFault);
        }
        notary_stream_validate(notary_stream)?;
    }
    Ok(())
}

fn notary_stream_validate(notary_stream: &NotaryStreamObservation) -> Result<(), NotaryVerdict> {
    let notary_kind_agreement = match notary_stream.notary_stream_kind {
        NotaryStream::NotaryStreamVideo => {
            notary_stream.notary_stream_video.is_some()
                && notary_stream.notary_stream_audio.is_none()
        }
        NotaryStream::NotaryStreamAudio => {
            notary_stream.notary_stream_audio.is_some()
                && notary_stream.notary_stream_video.is_none()
        }
    };
    if !notary_kind_agreement {
        return Err(NotaryVerdict::NotaryStreamFault);
    }
    let notary_timing = &notary_stream.notary_stream_timing;
    let notary_rational_presence = notary_timing.notary_timing_base.is_some()
        || notary_timing.notary_timing_origin.is_some()
        || notary_timing.notary_timing_duration.is_some();
    if !notary_rational_check(notary_timing.notary_timing_base)
        || (notary_timing.notary_timing_base.is_none() && notary_rational_presence)
        || notary_negative_check(notary_timing.notary_timing_duration)
        || (notary_timing.notary_timing_decimal.is_some() && notary_rational_presence)
        || notary_negative_check(
            notary_timing
                .notary_timing_decimal
                .as_ref()
                .and_then(|notary_decimal| notary_decimal.notary_span_duration),
        )
    {
        return Err(NotaryVerdict::NotaryTimingFault);
    }
    if let Some(notary_video) = &notary_stream.notary_stream_video {
        notary_video_validate(notary_video)?;
    }
    if let Some(notary_audio) = &notary_stream.notary_stream_audio {
        if notary_audio.notary_audio_rate == Some(0) {
            return Err(NotaryVerdict::NotaryRateFault(
                NotaryStream::NotaryStreamAudio,
            ));
        }
        if notary_audio.notary_audio_channel == Some(0)
            || notary_blank_check(notary_audio.notary_audio_layout.as_deref())
        {
            return Err(NotaryVerdict::NotaryChannelFault);
        }
        if notary_blank_check(notary_audio.notary_audio_encoding.as_deref()) {
            return Err(NotaryVerdict::NotaryEncodingFault(
                NotaryStream::NotaryStreamAudio,
            ));
        }
    }
    Ok(())
}

fn notary_video_validate(notary_video: &NotaryVideoObservation) -> Result<(), NotaryVerdict> {
    if notary_video.notary_video_width == Some(0) {
        return Err(NotaryVerdict::NotaryWidthFault);
    }
    if notary_video.notary_video_height == Some(0) {
        return Err(NotaryVerdict::NotaryHeightFault);
    }
    if !notary_rational_check(notary_video.notary_video_aspect) {
        return Err(NotaryVerdict::NotaryAspectFault);
    }
    if !notary_rational_check(notary_video.notary_video_rate) {
        return Err(NotaryVerdict::NotaryRateFault(
            NotaryStream::NotaryStreamVideo,
        ));
    }
    if notary_blank_check(notary_video.notary_video_encoding.as_deref())
        || notary_blank_check(notary_video.notary_video_pixel.as_deref())
        || notary_blank_check(notary_video.notary_video_range.as_deref())
    {
        return Err(NotaryVerdict::NotaryEncodingFault(
            NotaryStream::NotaryStreamVideo,
        ));
    }
    Ok(())
}

fn notary_size_create(
    notary_width: Option<u32>,
    notary_height: Option<u32>,
    notary_rotation: Option<i32>,
) -> NotarySize {
    match (notary_width, notary_height) {
        (Some(notary_width), Some(notary_height)) => {
            let (notary_size_width, notary_size_height) =
                notary_pair_resolve(notary_width, notary_height, notary_rotation);
            NotarySize::NotarySizeDimensions {
                notary_size_width,
                notary_size_height,
            }
        }
        _ => NotarySize::NotarySizeFraction,
    }
}

fn notary_pair_resolve(
    notary_first_value: u32,
    notary_second_value: u32,
    notary_rotation: Option<i32>,
) -> (u32, u32) {
    if notary_rotation.is_some_and(|notary_angle| notary_angle.rem_euclid(180) == 90) {
        (notary_second_value, notary_first_value)
    } else {
        (notary_first_value, notary_second_value)
    }
}

fn notary_presence_create(notary_streams: usize) -> NotaryPresence {
    if notary_streams == 0 {
        NotaryPresence::NotaryPresenceAbsence
    } else {
        NotaryPresence::NotaryPresenceExistence
    }
}

fn notary_rational_check(notary_ratio: Option<NotaryRatio>) -> bool {
    notary_ratio.is_none_or(|notary_ratio| {
        notary_ratio.notary_rational_numerator > 0 && notary_ratio.notary_rational_denominator > 0
    })
}

fn notary_negative_check(notary_duration: Option<i64>) -> bool {
    notary_duration.is_some_and(|notary_value| notary_value < 0)
}

fn notary_blank_check(notary_value: Option<&str>) -> bool {
    notary_value.is_some_and(|notary_entry| notary_entry.trim().is_empty())
}
