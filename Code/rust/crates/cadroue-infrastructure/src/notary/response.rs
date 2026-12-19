use cadroue_domain::notary::contract::{
    NotaryAudioObservation, NotaryObservation, NotaryRefusal, NotarySpanTiming, NotaryStream,
    NotaryStreamObservation, NotaryStreamTiming, NotaryVideoObservation,
};

use super::field::{
    notary_angle_parse, notary_bitrate_read, notary_count_read, notary_decimal_read,
    notary_duration_check, notary_duration_read, notary_extent_read, notary_index_read,
    notary_kind_read, notary_label_read, notary_present_read, notary_rational_read,
    notary_response_build,
};
use super::reading::{
    NotaryReading, NotaryReadingFailure, NotaryReadingFault, NotaryReadingStream, NotaryStreams,
};
use super::verdict;

fn notary_reading_parse(notary_string: &str) -> Result<NotaryReading, NotaryRefusal> {
    let notary_reading: NotaryReading =
        serde_json::from_str(notary_string).map_err(|notary_failure| {
            notary_response_build(None, "response", &notary_failure.to_string())
        })?;
    if let Some(notary_error) = notary_reading.notary_reading_failure.notary_presence_read() {
        let notary_failure_message = notary_fault_read(notary_error)?;
        return Err(verdict::notary_refusal_create(
            NotaryRefusal::NotaryRefusalMedia,
            &notary_failure_message,
        ));
    }
    Ok(notary_reading)
}

pub(super) fn notary_response_read(
    notary_string: &str,
    notary_stop_signal: &dyn Fn() -> bool,
) -> Result<NotaryObservation, NotaryRefusal> {
    let notary_reading = notary_reading_parse(notary_string)?;
    let notary_container = match notary_reading.notary_reading_container.0 {
        None => {
            return Err(notary_response_build(
                None,
                "format",
                "the response holds no format section",
            ));
        }
        Some(None) => {
            return Err(notary_response_build(
                None,
                "format",
                "the response holds a present null for the format section",
            ));
        }
        Some(Some(notary_container)) => notary_container,
    };
    let notary_streams = match notary_reading.notary_reading_streams {
        None => {
            return Err(notary_response_build(
                None,
                "streams",
                "the response holds no streams section",
            ));
        }
        Some(NotaryStreams::NotaryStreamsNullity) => {
            return Err(notary_response_build(
                None,
                "streams",
                "the response holds a present null for the streams section",
            ));
        }
        Some(NotaryStreams::NotaryStreamsExcess) => {
            return Err(verdict::notary_refusal_create(
                NotaryRefusal::NotaryRefusalLimit,
                verdict::NOTARY_STREAM_EXCESS,
            ));
        }
        Some(NotaryStreams::NotaryStreamsList(notary_streams)) => notary_streams,
    };
    let notary_observation_container = notary_span_read(
        &notary_container.notary_decimal_origin.0,
        &notary_container.notary_decimal_duration.0,
        None,
    )?;
    let notary_container_bitrate =
        notary_bitrate_read(&notary_container.notary_reading_bitrate.0, None, "bit_rate")?;
    let mut notary_stream_bitrate: Option<u64> = None;
    let mut notary_observation_streams = Vec::new();
    let mut notary_indexes: Vec<u32> = Vec::new();
    for notary_stream in notary_streams {
        verdict::notary_cancellation_check(
            notary_stop_signal,
            "the caller cancelled during the stream parse",
        )?;
        if let Some((notary_observation_stream, notary_bitrate)) =
            notary_observation_read(notary_stream, &mut notary_indexes)?
        {
            if let Some(notary_bitrate) = notary_bitrate {
                notary_stream_bitrate = Some(
                    notary_stream_bitrate
                        .unwrap_or(0)
                        .saturating_add(notary_bitrate),
                );
            }
            notary_observation_streams.push(notary_observation_stream);
        }
    }
    Ok(NotaryObservation {
        notary_observation_container,
        notary_observation_bitrate: notary_container_bitrate.or(notary_stream_bitrate),
        notary_observation_streams,
    })
}

fn notary_fault_read(notary_error: &NotaryReadingFault) -> Result<String, NotaryRefusal> {
    let notary_string = notary_error
        .notary_reading_message
        .notary_presence_read()
        .map(String::as_str);
    if let Some(notary_string) = notary_string {
        verdict::notary_field_check(notary_string, None, "error")?;
    }
    let notary_code = notary_present_read(notary_error.notary_reading_code.0, None, "error")?;
    let notary_failure_message = notary_string.unwrap_or("the error object holds no text");
    Ok(match notary_code {
        Some(notary_code) => format!("{notary_code}: {notary_failure_message}"),
        None => notary_failure_message.to_owned(),
    })
}

pub(super) fn notary_failure_read(notary_string: &str) -> Result<Option<String>, NotaryRefusal> {
    let Ok(notary_reading) = serde_json::from_str::<NotaryReadingFailure>(notary_string) else {
        return Ok(None);
    };
    let Some(notary_error) = notary_reading.notary_reading_failure.notary_presence_read() else {
        return Ok(None);
    };
    notary_fault_read(notary_error).map(Some)
}

fn notary_span_read(
    notary_origin: &Option<Option<String>>,
    notary_duration: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
) -> Result<NotarySpanTiming, NotaryRefusal> {
    Ok(NotarySpanTiming {
        notary_span_origin: notary_decimal_read(notary_origin, notary_stream_index, "start_time")?,
        notary_span_duration: notary_duration_read(
            notary_duration,
            notary_stream_index,
            "duration",
        )?,
    })
}

fn notary_observation_read(
    notary_stream: NotaryReadingStream,
    notary_indexes: &mut Vec<u32>,
) -> Result<Option<(NotaryStreamObservation, Option<u64>)>, NotaryRefusal> {
    let notary_stream_hint = notary_stream
        .notary_reading_index
        .0
        .flatten()
        .and_then(|notary_index| u32::try_from(notary_index).ok());
    let Some(notary_stream_kind) =
        notary_kind_read(&notary_stream.notary_reading_kind.0, notary_stream_hint)?
    else {
        return Ok(None);
    };
    if matches!(notary_stream_kind, NotaryStream::NotaryStreamVideo)
        && notary_stream
            .notary_reading_disposition
            .notary_presence_read()
            .and_then(|notary_disposition| notary_disposition.notary_reading_picture.0.flatten())
            == Some(1)
    {
        return Ok(None);
    }
    let notary_index = notary_index_read(notary_stream.notary_reading_index.0)?;
    if notary_indexes.contains(&notary_index) {
        return Err(notary_response_build(
            Some(notary_index),
            "index",
            "two streams share one index",
        ));
    }
    notary_indexes.push(notary_index);
    let notary_bitrate = notary_bitrate_read(
        &notary_stream.notary_reading_bitrate.0,
        Some(notary_index),
        "bit_rate",
    )?;
    let notary_stream_timing = notary_timing_read(&notary_stream, notary_index)?;
    let (notary_stream_video, notary_stream_audio) = match notary_stream_kind {
        NotaryStream::NotaryStreamVideo => {
            (Some(notary_video_read(&notary_stream, notary_index)?), None)
        }
        NotaryStream::NotaryStreamAudio => {
            (None, Some(notary_audio_read(&notary_stream, notary_index)?))
        }
    };
    Ok(Some((
        NotaryStreamObservation {
            notary_stream_index: notary_index,
            notary_stream_kind,
            notary_stream_timing,
            notary_stream_video,
            notary_stream_audio,
        },
        notary_bitrate,
    )))
}

fn notary_timing_read(
    notary_stream: &NotaryReadingStream,
    notary_stream_index: u32,
) -> Result<NotaryStreamTiming, NotaryRefusal> {
    let notary_timing_base = notary_rational_read(
        &notary_stream.notary_reading_base.0,
        '/',
        Some(notary_stream_index),
        "time_base",
    )?;
    let Some(notary_timing_base) = notary_timing_base else {
        let notary_span = notary_span_read(
            &notary_stream.notary_decimal_origin.0,
            &notary_stream.notary_decimal_duration.0,
            Some(notary_stream_index),
        )?;
        let notary_timing_decimal = (notary_span.notary_span_origin.is_some()
            || notary_span.notary_span_duration.is_some())
        .then_some(notary_span);
        return Ok(NotaryStreamTiming {
            notary_timing_base: None,
            notary_timing_origin: None,
            notary_timing_duration: None,
            notary_timing_decimal,
        });
    };
    let notary_timing_duration = notary_duration_check(
        notary_present_read(
            notary_stream.notary_reading_duration.0,
            Some(notary_stream_index),
            "duration_ts",
        )?,
        Some(notary_stream_index),
        "duration_ts",
        "the tick duration is negative",
    )?;
    let notary_timing_origin = notary_present_read(
        notary_stream.notary_reading_origin.0,
        Some(notary_stream_index),
        "start_pts",
    )?;
    Ok(NotaryStreamTiming {
        notary_timing_base: Some(notary_timing_base),
        notary_timing_origin,
        notary_timing_duration,
        notary_timing_decimal: None,
    })
}

fn notary_video_read(
    notary_stream: &NotaryReadingStream,
    notary_stream_index: u32,
) -> Result<NotaryVideoObservation, NotaryRefusal> {
    let notary_index = Some(notary_stream_index);
    Ok(NotaryVideoObservation {
        notary_video_width: notary_extent_read(
            notary_stream.notary_reading_width.0,
            notary_index,
            "width",
        )?,
        notary_video_height: notary_extent_read(
            notary_stream.notary_reading_height.0,
            notary_index,
            "height",
        )?,
        notary_video_aspect: notary_rational_read(
            &notary_stream.notary_reading_aspect.0,
            ':',
            notary_index,
            "sample_aspect_ratio",
        )?,
        notary_video_rate: notary_rational_read(
            &notary_stream.notary_reading_rate.0,
            '/',
            notary_index,
            "avg_frame_rate",
        )?,
        notary_video_encoding: notary_label_read(
            &notary_stream.notary_reading_decoder.0,
            notary_index,
            "codec_name",
        )?,
        notary_video_pixel: notary_label_read(
            &notary_stream.notary_reading_pixel.0,
            notary_index,
            "pix_fmt",
        )?,
        notary_video_range: notary_label_read(
            &notary_stream.notary_reading_range.0,
            notary_index,
            "color_range",
        )?,
        notary_video_rotation: notary_rotation_read(notary_stream),
    })
}

fn notary_rotation_read(notary_stream: &NotaryReadingStream) -> Option<i32> {
    if let Some(notary_sides) = notary_stream.notary_reading_sides.notary_presence_read() {
        let notary_angle_read = |notary_side: &super::reading::NotaryReadingSide| {
            notary_side
                .notary_side_rotation
                .0
                .flatten()
                .and_then(notary_angle_parse)
        };
        if let Some(notary_angle) = notary_sides
            .iter()
            .filter(|notary_side| {
                notary_side
                    .notary_side_kind
                    .notary_presence_read()
                    .is_some_and(|notary_kind| {
                        notary_kind.to_ascii_lowercase().contains("display matrix")
                    })
            })
            .find_map(notary_angle_read)
            .or_else(|| notary_sides.iter().find_map(notary_angle_read))
        {
            return Some(notary_angle);
        }
    }
    notary_stream
        .notary_reading_tags
        .notary_presence_read()
        .and_then(|notary_tags| notary_tags.notary_reading_rotation.notary_presence_read())
        .and_then(|notary_content| notary_content.trim().parse::<f64>().ok())
        .and_then(notary_angle_parse)
}

fn notary_audio_read(
    notary_stream: &NotaryReadingStream,
    notary_stream_index: u32,
) -> Result<NotaryAudioObservation, NotaryRefusal> {
    let notary_index = Some(notary_stream_index);
    Ok(NotaryAudioObservation {
        notary_audio_rate: notary_count_read(
            &notary_stream.notary_audio_rate.0,
            notary_index,
            "sample_rate",
        )?,
        notary_audio_channel: notary_extent_read(
            notary_stream.notary_audio_channel.0,
            notary_index,
            "channels",
        )?,
        notary_audio_layout: notary_label_read(
            &notary_stream.notary_audio_layout.0,
            notary_index,
            "channel_layout",
        )?,
        notary_audio_encoding: notary_label_read(
            &notary_stream.notary_reading_decoder.0,
            notary_index,
            "codec_name",
        )?,
    })
}
