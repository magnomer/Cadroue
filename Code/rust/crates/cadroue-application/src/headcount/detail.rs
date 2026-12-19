use super::{contract::*, reading};
use crate::wharf::contract::*;
use alloc::{string::String, vec::Vec};
use cadroue_domain::{
    forge::contract::ForgeExitReading, headcount::contract as domain,
    waybill::contract::WaybillMoment,
};

pub(super) fn headcount_time_convert(headcount_moment: HeadcountMoment) -> WaybillMoment {
    WaybillMoment {
        waybill_moment_ticks: headcount_moment.headcount_moment_ticks,
        waybill_moment_offset: headcount_moment.headcount_moment_offset,
    }
}
pub(super) fn headcount_stamp_read(headcount_moment: WaybillMoment) -> HeadcountMoment {
    HeadcountMoment {
        headcount_moment_ticks: headcount_moment.waybill_moment_ticks,
        headcount_moment_offset: headcount_moment.waybill_moment_offset,
    }
}
fn headcount_time_read(headcount_moment: WharfMoment) -> HeadcountMoment {
    HeadcountMoment {
        headcount_moment_ticks: headcount_moment.wharf_moment_ticks,
        headcount_moment_offset: headcount_moment.wharf_moment_offset,
    }
}
pub(super) fn headcount_meter_convert(headcount_meter: domain::HeadcountMeter) -> HeadcountMeter {
    HeadcountMeter {
        headcount_span: headcount_meter.headcount_span,
        headcount_speed: headcount_meter.headcount_speed,
        headcount_ratio: headcount_meter.headcount_ratio,
    }
}
pub(super) fn headcount_job_build(
    headcount_entry: &HeadcountEntry,
    headcount_meter: domain::HeadcountMeter,
    headcount_source: Option<String>,
    headcount_output: Option<String>,
    headcount_size: Option<i64>,
    headcount_conversion: (bool, bool),
    headcount_exit: Option<ForgeExitReading>,
) -> HeadcountJob {
    let headcount_item = &headcount_entry.headcount_item;
    let headcount_state = &headcount_item.wharf_run_state;
    let headcount_time = &headcount_state.wharf_run_time;
    let headcount_video = &headcount_item.wharf_output.wharf_encoding_video;
    let headcount_audio = &headcount_item.wharf_output.wharf_encoding_audio;
    let headcount_sound = headcount_item.wharf_kind == WharfKind::WharfKindAudio;
    let mut headcount_source_side = headcount_side_read(
        headcount_item.wharf_source_media.as_ref(),
        headcount_size,
        headcount_source,
        &headcount_entry.headcount_source_fact,
        None,
        false,
    );
    if headcount_entry.headcount_merge_seconds > 0.0 {
        headcount_source_side.headcount_duration = HeadcountFact::HeadcountFactValue(
            (headcount_entry.headcount_merge_seconds * 1000.0 + 0.5) as i64,
        );
    }
    HeadcountJob {
        headcount_source: headcount_source_side,
        headcount_output: headcount_side_read(
            headcount_state.wharf_run_media.as_ref(),
            headcount_state.wharf_run_bytes,
            headcount_output,
            &headcount_entry.headcount_output_fact,
            Some(headcount_video),
            headcount_sound,
        ),
        headcount_sound,
        headcount_meter: headcount_meter_convert(headcount_meter),
        headcount_condition: reading::headcount_condition_read(headcount_state.wharf_state),
        headcount_phase: headcount_entry.headcount_phase,
        headcount_keeper: headcount_entry.headcount_keeper,
        headcount_message: headcount_state.wharf_run_message.clone(),
        headcount_exit: headcount_exit.map(|headcount_reading| HeadcountExit {
            headcount_exit_code: headcount_reading.forge_exit_code,
            headcount_exit_key: headcount_reading.forge_exit_key,
            headcount_exit_symbol: headcount_reading.forge_exit_symbol,
            headcount_exit_visibility: headcount_reading.forge_exit_visibility,
        }),
        headcount_tab: headcount_entry.headcount_tab.clone(),
        headcount_sources: if headcount_item.wharf_kind == WharfKind::WharfKindCombination {
            headcount_item.wharf_merge_sources.clone()
        } else {
            Vec::from([headcount_item.wharf_source.clone()])
        },
        headcount_destination: headcount_item.wharf_output_path.clone(),
        headcount_creation: headcount_time_read(headcount_item.wharf_time),
        headcount_onset: headcount_time.wharf_start_time.map(headcount_time_read),
        headcount_terminus: headcount_time.wharf_finish_time.map(headcount_time_read),
        headcount_attempt_number: headcount_entry.headcount_attempt_number,
        headcount_urgency: headcount_entry.headcount_urgency,
        headcount_video: headcount_encoding_read(
            &headcount_video.wharf_video_stream,
            headcount_conversion.0,
            &headcount_video.wharf_video_pixel,
            "",
            "",
        ),
        headcount_audio: headcount_encoding_read(
            &headcount_audio.wharf_audio_stream,
            headcount_conversion.1,
            "",
            &headcount_audio.wharf_audio_sample,
            &headcount_audio.wharf_audio_channels,
        ),
    }
}
fn headcount_encoding_read(
    headcount_stream: &WharfEncodingStream,
    headcount_conversion: bool,
    headcount_pixel: &str,
    headcount_samplerate: &str,
    headcount_channels: &str,
) -> HeadcountEncoding {
    HeadcountEncoding {
        headcount_mode: headcount_stream.wharf_stream_mode.clone(),
        headcount_stream: headcount_stream.wharf_stream_selection.clone(),
        headcount_conversion,
        headcount_encoder: headcount_stream.wharf_stream_encoder.clone(),
        headcount_control: headcount_stream.wharf_stream_rate.clone(),
        headcount_quality: headcount_stream.wharf_stream_quality.clone(),
        headcount_speed: (!headcount_stream.wharf_stream_speed.is_empty())
            .then(|| headcount_stream.wharf_stream_speed.clone()),
        headcount_pixel: String::from(headcount_pixel),
        headcount_extras: headcount_stream.wharf_stream_extras.clone(),
        headcount_samplerate: String::from(headcount_samplerate),
        headcount_channels: String::from(headcount_channels),
    }
}
fn headcount_side_read(
    headcount_media: Option<&WharfMedia>,
    headcount_size: Option<i64>,
    headcount_extension: Option<String>,
    headcount_measurement: &HeadcountMeasurement,
    headcount_setting: Option<&WharfEncodingVideo>,
    headcount_sound: bool,
) -> HeadcountSide {
    let headcount_sound = headcount_sound
        || headcount_media.is_some_and(|headcount_media| {
            headcount_media.wharf_media_video == WharfPresence::WharfPresenceAbsence
                && headcount_media.wharf_media_audio == WharfPresence::WharfPresenceExistence
        });
    let headcount_scale = if headcount_sound {
        Some(HeadcountScale::HeadcountScaleSound)
    } else {
        headcount_media.and_then(headcount_scale_read).or_else(|| {
            headcount_setting
                .filter(|headcount_video| !headcount_video.wharf_video_size.is_empty())
                .map(|headcount_video| {
                    HeadcountScale::HeadcountScaleSetting(headcount_video.wharf_video_size.clone())
                })
        })
    };
    let headcount_rate = if headcount_sound {
        Some(HeadcountRate::HeadcountRateSound)
    } else {
        headcount_media.and_then(headcount_rate_read).or_else(|| {
            headcount_setting
                .filter(|headcount_video| !headcount_video.wharf_video_fps.is_empty())
                .map(|headcount_video| {
                    HeadcountRate::HeadcountRateSetting(headcount_video.wharf_video_fps.clone())
                })
        })
    };
    let headcount_duration = headcount_media
        .and_then(|headcount_media| headcount_media.wharf_media_duration)
        .and_then(|headcount_value| i64::try_from(headcount_value / 1_000_000).ok());
    HeadcountSide {
        headcount_size: headcount_fact_read(headcount_size, headcount_measurement),
        headcount_scale: headcount_fact_read(headcount_scale, headcount_measurement),
        headcount_rate: headcount_fact_read(headcount_rate, headcount_measurement),
        headcount_keyframe: headcount_fact_read(
            headcount_measurement.headcount_keyframe,
            headcount_measurement,
        ),
        headcount_duration: headcount_fact_read(headcount_duration, headcount_measurement),
        headcount_loudness: headcount_fact_read(
            headcount_measurement.headcount_loudness,
            headcount_measurement,
        ),
        headcount_coding: headcount_media.and_then(|headcount_media| {
            if headcount_sound {
                headcount_media.wharf_audio_coding.clone()
            } else {
                headcount_media.wharf_media_coding.clone()
            }
        }),
        headcount_bitrate: headcount_media
            .and_then(|headcount_media| headcount_media.wharf_media_bitrate)
            .and_then(|headcount_value| i64::try_from(headcount_value).ok()),
        headcount_samplerate: headcount_media
            .and_then(|headcount_media| headcount_media.wharf_media_samplerate)
            .and_then(|headcount_value| i32::try_from(headcount_value).ok()),
        headcount_extension,
    }
}
fn headcount_scale_read(headcount_media: &WharfMedia) -> Option<HeadcountScale> {
    let WharfSize::WharfSizeDimensions {
        wharf_size_width,
        wharf_size_height,
    } = headcount_media.wharf_media_size
    else {
        return None;
    };
    Some(HeadcountScale::HeadcountScaleMedia(
        i32::try_from(wharf_size_width).ok()?,
        i32::try_from(wharf_size_height).ok()?,
    ))
}
fn headcount_rate_read(headcount_media: &WharfMedia) -> Option<HeadcountRate> {
    headcount_media
        .wharf_media_rate
        .filter(|headcount_rate| headcount_rate.wharf_ratio_denominator > 0)
        .map(|headcount_rate| {
            HeadcountRate::HeadcountRateMedia(
                headcount_rate.wharf_ratio_numerator as f64
                    / headcount_rate.wharf_ratio_denominator as f64,
            )
        })
}
fn headcount_fact_read<Figure>(
    headcount_value: Option<Figure>,
    headcount_measurement: &HeadcountMeasurement,
) -> HeadcountFact<Figure> {
    match headcount_value {
        Some(headcount_value) => HeadcountFact::HeadcountFactValue(headcount_value),
        None if headcount_measurement.headcount_measurement_flag => {
            HeadcountFact::HeadcountFactMeasurement
        }
        None => HeadcountFact::HeadcountFactAbsence,
    }
}
